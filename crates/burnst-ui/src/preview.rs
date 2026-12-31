//! Standalone Burn.st preview window.
//!
//! `burnst-preview` embeds the same chrome and side panels that the Burn.st
//! port of Servoshell uses, on top of a small simulated web viewport. It is
//! the fastest way to try the interface, the themes, the widget start page,
//! the security panels and the extension converter without building the
//! Servo engine.

use std::time::{Duration, Instant};

use burnst_core::WIDGET_IDS;
use burnst_guard::{analyze_url, PhishReport, RiskLevel};
use burnst_shield::ResourceType;
use egui::{
    Align2, Color32, CursorIcon, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui,
    Vec2, ViewportBuilder,
};

use crate::chrome::{self, ChromeAction, TabInfo};
use crate::color::{host_color, mix, with_alpha, Palette};
use crate::icons::{draw_icon, Icon};
use crate::widgets::{bold, font, semibold, truncate};
use crate::{apply_egui_theme, default_settings_path, BurnstUi, Panel as SidePanel};

/// Anti-phishing state attached to a tab.
enum PhishOverlay {
    /// Interstitial shown before committing `target`; `tab.url` stays on the
    /// page the user came from until they choose.
    Warn { target: String, report: PhishReport },
    /// The risky URL was committed and the block page replaces the document.
    Blocked { report: PhishReport },
}

struct PreviewTab {
    id: u64,
    title: String,
    url: String,
    history: Vec<String>,
    pos: usize,
    blocked_rule: Option<String>,
    phish: Option<PhishOverlay>,
}

/// Action produced by the simulated page area.
enum PageAction {
    Go(String),
    OpenPanel(SidePanel),
    PhishWarnContinue(String),
    PhishWarnDismiss,
    PhishBlockedBack,
}

const SHORTCUTS: [(&str, &str, &str); 6] = [
    ("GitHub", "github.com", "https://github.com"),
    ("Wikipédia", "fr.wikipedia.org", "https://fr.wikipedia.org"),
    ("Hacker News", "news.ycombinator.com", "https://news.ycombinator.com"),
    ("Le Monde", "www.lemonde.fr", "https://www.lemonde.fr"),
    ("MDN", "developer.mozilla.org", "https://developer.mozilla.org"),
    ("Servo", "servo.org", "https://servo.org"),
];

/// Launch the preview application.
pub fn run() -> eframe::Result<()> {
    let icon_data = load_preview_icon();
    let mut viewport = ViewportBuilder::default()
        .with_inner_size([1420.0, 880.0])
        .with_min_inner_size([960.0, 600.0])
        .with_decorations(false)
        .with_transparent(false)
        .with_title("Burn.st");
    if let Some(icon) = icon_data {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Burn.st",
        options,
        Box::new(|cc| {
            crate::widgets::install_fonts(&cc.egui_ctx);
            let path = preview_config_path();
            let mut state = BurnstUi::with_settings_file(path);
            state.preview = true;
            state.custom_titlebar = true;
            state.panel = Some(SidePanel::Shield);
            apply_egui_theme(&cc.egui_ctx, &state.theme);
            Ok(Box::new(PreviewApp::new(state)) as Box<dyn eframe::App>)
        }),
    )
}

fn load_preview_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/burnst_64.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn preview_config_path() -> std::path::PathBuf {
    if let Some(dir) = std::env::var_os("BURNST_PREVIEW_CONFIG_DIR") {
        return std::path::PathBuf::from(dir).join("settings.json");
    }
    default_settings_path()
}

struct PreviewApp {
    state: BurnstUi,
    tabs: Vec<PreviewTab>,
    active: u64,
    next_id: u64,
    /// `BURNST_PREVIEW_SCREENSHOT=<path>`: render a frame to a PNG file and exit.
    shot_path: Option<std::path::PathBuf>,
    shot_frames: u32,
    shot_requested: bool,
    started: Instant,
}

impl PreviewApp {
    fn new(state: BurnstUi) -> Self {
        let mut app = Self {
            state,
            tabs: Vec::new(),
            active: 0,
            next_id: 1,
            shot_path: std::env::var_os("BURNST_PREVIEW_SCREENSHOT").map(std::path::PathBuf::from),
            shot_frames: 0,
            shot_requested: false,
            started: Instant::now(),
        };
        if let Ok(panel) = std::env::var("BURNST_PREVIEW_PANEL") {
            app.state.panel = match panel.to_ascii_lowercase().as_str() {
                "shield" | "bouclier" => Some(SidePanel::Shield),
                "security" | "securite" | "sécurité" => Some(SidePanel::Security),
                "vault" | "coffre" => Some(SidePanel::Vault),
                "tor" => Some(SidePanel::Tor),
                "bookmarks" | "favoris" => Some(SidePanel::Bookmarks),
                "appearance" | "apparence" => Some(SidePanel::Appearance),
                "extensions" => Some(SidePanel::Extensions),
                "settings" | "reglages" | "réglages" => Some(SidePanel::Settings),
                "none" | "closed" => None,
                _ => app.state.panel,
            };
        }
        let id = app.alloc_id();
        app.tabs.push(PreviewTab {
            id,
            title: "Nouvel onglet".into(),
            url: String::new(),
            history: Vec::new(),
            pos: 0,
            blocked_rule: None,
            phish: None,
        });
        app.active = id;
        let id = app.alloc_id();
        app.tabs.push(PreviewTab {
            id,
            title: "Servo — Moteur de rendu web".into(),
            url: "https://servo.org".into(),
            history: vec!["https://servo.org".into()],
            pos: 0,
            blocked_rule: None,
            phish: None,
        });
        let id = app.alloc_id();
        app.tabs.push(PreviewTab {
            id,
            title: "GitHub — l1m00ns/burn.st".into(),
            url: "https://github.com/l1m00ns/burn.st".into(),
            history: vec!["https://github.com/l1m00ns/burn.st".into()],
            pos: 0,
            blocked_rule: None,
            phish: None,
        });
        app
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn active_index(&self) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == self.active)
    }

    fn tab_infos(&self) -> Vec<TabInfo> {
        self.tabs
            .iter()
            .map(|t| TabInfo {
                id: t.id,
                title: t.title.clone(),
                url: t.url.clone(),
                favicon: None,
            })
            .collect()
    }

    fn sync_address(&mut self) {
        let url = self
            .active_index()
            .map(|i| self.tabs[i].url.clone())
            .unwrap_or_default();
        self.state.note_url_changed(&url);
    }

    fn new_tab(&mut self) {
        let id = self.alloc_id();
        self.tabs.push(PreviewTab {
            id,
            title: "Nouvel onglet".into(),
            url: String::new(),
            history: Vec::new(),
            pos: 0,
            blocked_rule: None,
            phish: None,
        });
        self.active = id;
        self.state.address_dirty = false;
        self.sync_address();
    }

    fn close_tab(&mut self, id: u64) {
        let Some(index) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        self.tabs.remove(index);
        if self.tabs.is_empty() {
            let new_id = self.alloc_id();
            self.tabs.push(PreviewTab {
                id: new_id,
                title: "Nouvel onglet".into(),
                url: String::new(),
                history: Vec::new(),
                pos: 0,
                blocked_rule: None,
                phish: None,
            });
            self.active = new_id;
        } else if self.active == id {
            let neighbour = index.min(self.tabs.len() - 1);
            self.active = self.tabs[neighbour].id;
        }
        self.state.address_dirty = false;
        self.sync_address();
    }

    /// Commit `clean` as the new current page of the active tab, pushing it on
    /// the history stack. Clears any anti-phishing overlay.
    fn commit_navigation(&mut self, clean: &str) {
        let Some(index) = self.active_index() else {
            self.new_tab();
            return;
        };
        let (title, blocked_rule) = self.describe(clean);
        let tab = &mut self.tabs[index];
        tab.phish = None;
        if tab.url.is_empty() || tab.history.is_empty() {
            tab.history = vec![clean.to_string()];
            tab.pos = 0;
        } else {
            let keep = tab.pos + 1;
            tab.history.truncate(keep);
            tab.history.push(clean.to_string());
            tab.pos = tab.history.len() - 1;
        }
        tab.url = clean.to_string();
        tab.title = title;
        tab.blocked_rule = blocked_rule;
        self.state.address_dirty = false;
        self.state.note_url_changed(&self.tabs[index].url);
    }

    fn navigate(&mut self, raw: &str) {
        let Some(index) = self.active_index() else {
            self.new_tab();
            return;
        };
        let raw = raw.trim();
        if raw.is_empty() {
            return;
        }
        let clean = if self.state.settings.shield.strip_tracking_params && self.state.shield_active() {
            burnst_shield::strip_tracking_params(raw)
        } else {
            raw.to_string()
        };
        let anti_phishing = self.state.settings.security.anti_phishing;
        let action = self.state.settings.security.phishing_action.clone();
        let web = clean.starts_with("http://") || clean.starts_with("https://");
        if anti_phishing && web {
            let report = analyze_url(&clean);
            if report.level != RiskLevel::Safe {
                if action == "block" {
                    self.commit_navigation(&clean);
                    if let Some(idx) = self.active_index() {
                        let tab = &mut self.tabs[idx];
                        tab.title = "Site bloqué · Hameçonnage".into();
                        tab.phish = Some(PhishOverlay::Blocked { report });
                    }
                    return;
                }
                self.tabs[index].phish = Some(PhishOverlay::Warn { target: clean, report });
                return;
            }
        }
        self.commit_navigation(&clean);
    }

    /// Title + optional blocking rule for a URL, given the current shield state.
    fn describe(&self, url: &str) -> (String, Option<String>) {
        if url.is_empty() || url == "burnst://start" {
            return ("Nouvel onglet".into(), None);
        }
        let host = burnst_shield::host_from_url(url).unwrap_or_default();
        if self.state.shield_active() && !host.is_empty() {
            if let burnst_shield::Verdict::Block { rule } =
                self.state
                    .shield
                    .check(&burnst_shield::Request::new(url, "", ResourceType::Document))
            {
                return ("Site bloqué · Burn.st".into(), Some(rule));
            }
        }
        (title_for(url, &host), None)
    }

    fn jump_history(&mut self, delta: i32) {
        let Some(index) = self.active_index() else {
            return;
        };
        let tab = &mut self.tabs[index];
        if delta < 0 && matches!(tab.phish, Some(PhishOverlay::Warn { .. })) {
            tab.phish = None;
            return;
        }
        let new_pos = tab.pos as i32 + delta;
        if new_pos < 0 || new_pos as usize >= tab.history.len() {
            return;
        }
        tab.pos = new_pos as usize;
        tab.phish = None;
        let url = tab.history[tab.pos].clone();
        let (title, rule) = self.describe(&url);
        let tab = &mut self.tabs[index];
        tab.url = url;
        tab.title = title;
        tab.blocked_rule = rule;
        self.state.address_dirty = false;
        self.sync_address();
    }

    fn handle(&mut self, ctx: &egui::Context, action: ChromeAction) {
        match action {
            ChromeAction::Back => self.jump_history(-1),
            ChromeAction::Forward => self.jump_history(1),
            ChromeAction::Reload | ChromeAction::Stop => {}
            ChromeAction::Go(url) => self.navigate(&url),
            ChromeAction::SelectTab(id) => {
                self.active = id;
                self.state.address_dirty = false;
                self.sync_address();
            }
            ChromeAction::CloseTab(id) => self.close_tab(id),
            ChromeAction::NewTab | ChromeAction::NewWindow => self.new_tab(),
            ChromeAction::Minimize => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
            ChromeAction::ToggleMaximize => {
                let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
            }
            ChromeAction::CloseWindow => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            ChromeAction::StartDrag => ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag),
        }
    }

    fn handle_page_action(&mut self, action: PageAction) {
        match action {
            PageAction::Go(url) => self.navigate(&url),
            PageAction::OpenPanel(panel) => self.state.panel = Some(panel),
            PageAction::PhishWarnContinue(url) => {
                self.commit_navigation(&url);
            }
            PageAction::PhishWarnDismiss => {
                if let Some(index) = self.active_index() {
                    self.tabs[index].phish = None;
                }
            }
            PageAction::PhishBlockedBack => {
                let Some(index) = self.active_index() else {
                    return;
                };
                self.tabs[index].phish = None;
                if self.tabs[index].pos > 0 {
                    self.tabs[index].pos -= 1;
                    let url = self.tabs[index].history[self.tabs[index].pos].clone();
                    let (title, rule) = self.describe(&url);
                    let tab = &mut self.tabs[index];
                    tab.url = url;
                    tab.title = title;
                    tab.blocked_rule = rule;
                } else {
                    let tab = &mut self.tabs[index];
                    tab.url.clear();
                    tab.title = "Nouvel onglet".into();
                    tab.history.clear();
                    tab.pos = 0;
                    tab.blocked_rule = None;
                }
                self.state.address_dirty = false;
                self.sync_address();
            }
        }
    }
}

impl eframe::App for PreviewApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let infos = self.tab_infos();
        let (can_back, can_forward) = self
            .active_index()
            .map(|i| {
                let t = &self.tabs[i];
                (
                    t.pos > 0 || matches!(t.phish, Some(PhishOverlay::Warn { .. })),
                    t.pos + 1 < t.history.len(),
                )
            })
            .unwrap_or((false, false));
        self.state.window_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let output = chrome::show_chrome(ui, &mut self.state, &infos, Some(self.active), can_back, can_forward, false);
        for action in output.actions {
            self.handle(&ctx, action);
        }

        let palette = Palette::from_theme(&self.state.theme);
        let mut page_actions: Vec<PageAction> = Vec::new();

        // Snapshot of what the central viewport must draw.
        enum Page {
            Start,
            Blocked { url: String, rule: String },
            PhishWarn { target: String, report: PhishReport },
            PhishBlocked { url: String, report: PhishReport },
            Site { url: String, title: String },
        }
        let page = match self.active_index() {
            Some(i) => {
                let t = &self.tabs[i];
                match &t.phish {
                    Some(PhishOverlay::Warn { target, report }) => Page::PhishWarn {
                        target: target.clone(),
                        report: report.clone(),
                    },
                    _ if t.blocked_rule.is_some() => Page::Blocked {
                        url: t.url.clone(),
                        rule: t.blocked_rule.clone().unwrap_or_default(),
                    },
                    Some(PhishOverlay::Blocked { report }) => Page::PhishBlocked {
                        url: t.url.clone(),
                        report: report.clone(),
                    },
                    None if t.url.is_empty() || t.url == "burnst://start" => Page::Start,
                    _ => Page::Site {
                        url: t.url.clone(),
                        title: t.title.clone(),
                    },
                }
            }
            None => Page::Start,
        };

        if matches!(&page, Page::Start) {
            let widgets = &self.state.settings.appearance.new_tab_widgets;
            let tor_widget = widgets.iter().any(|w| w.id == "tor" && w.enabled);
            if tor_widget && !self.state.tor.busy() {
                let stale = self
                    .state
                    .tor
                    .last_probe
                    .map(|at| at.elapsed() > Duration::from_secs(6))
                    .unwrap_or(true);
                if stale {
                    let snapshot = self.state.settings.tor.clone();
                    self.state.tor.start_probe(&snapshot);
                }
            }
            if widgets.iter().any(|w| w.id == "clock" && w.enabled) {
                ctx.request_repaint_after(Duration::from_millis(1000));
            }
        }

        let inset = output.viewport_inset;
        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(palette.chrome_bg())
                    .inner_margin(Margin {
                        left: inset as i8,
                        right: inset as i8,
                        top: if inset > 0.0 { 2 } else { 0 },
                        bottom: inset as i8,
                    }),
            )
            .show(ui, |ui| {
                let vp_rect = ui.max_rect();
                ui.painter().rect_filled(vp_rect, 0u8, palette.bg);
                match page {
                    Page::Start => draw_start_page(ui, &mut self.state, &palette, &mut page_actions),
                    Page::Blocked { url, rule } => draw_blocked_page(ui, &palette, &url, &rule),
                    Page::PhishWarn { target, report } => {
                        draw_phish_warn_page(ui, &palette, &target, &report, &mut page_actions)
                    }
                    Page::PhishBlocked { url, report } => {
                        draw_phish_blocked_page(ui, &palette, &url, &report, &mut page_actions)
                    }
                    Page::Site { url, title } => draw_site_page(ui, &palette, &url, &title),
                }
                chrome::draw_viewport_frame(&ctx, vp_rect, &palette, self.state.window_maximized);
            });

        for action in page_actions {
            self.handle_page_action(action);
        }

        if self.state.needs_background_tick() {
            ctx.request_repaint_after(Duration::from_millis(160));
        }

        // Headless verification: dump one frame to PNG once lists are loaded.
        if let Some(path) = self.shot_path.clone() {
            self.shot_frames += 1;
            let lists_settled = !self.state.shield_loading || self.started.elapsed() > Duration::from_secs(22);
            let settle_delay = if std::env::var_os("BURNST_PREVIEW_SHOT_FAST").is_some() {
                Duration::from_millis(200)
            } else {
                Duration::from_millis(400)
            };
            if !self.shot_requested && self.shot_frames >= 3 && lists_settled && self.started.elapsed() > settle_delay {
                self.shot_requested = true;
                let ctx2 = ctx.clone();
                ctx.request_screenshot(move |image| {
                    let [w, h] = image.resolution();
                    let raw = image.as_raw();
                    match image::save_buffer(&path, raw, w as u32, h as u32, image::ExtendedColorType::Rgba8) {
                        Ok(()) => eprintln!("[burnst-preview] capture_enregistree {} {}x{}", path.display(), w, h),
                        Err(err) => eprintln!("[burnst-preview] capture_echec {err}"),
                    }
                    ctx2.send_viewport_cmd(egui::ViewportCommand::Close);
                });
                ctx.request_repaint();
            }
            if !self.shot_requested {
                ctx.request_repaint_after(Duration::from_millis(80));
            }
        }
    }
}

// ───────────────────────────── Start page ─────────────────────────────

#[derive(Clone, Copy)]
struct LocalTime {
    year: u32,
    month: u32,
    day: u32,
    /// 0 = dimanche, 1 = lundi, …, 6 = samedi.
    weekday: u32,
    hour: u32,
    minute: u32,
    second: u32,
}

#[cfg(windows)]
mod win_time {
    #[repr(C)]
    pub struct SystemTime {
        pub year: u16,
        pub month: u16,
        pub day_of_week: u16,
        pub day: u16,
        pub hour: u16,
        pub minute: u16,
        pub second: u16,
        pub milliseconds: u16,
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetLocalTime(lp_system_time: *mut SystemTime);
    }
}

#[cfg(windows)]
fn local_time() -> LocalTime {
    let mut st = win_time::SystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe { win_time::GetLocalTime(&mut st) };
    LocalTime {
        year: st.year as u32,
        month: st.month as u32,
        day: st.day as u32,
        weekday: st.day_of_week as u32,
        hour: st.hour as u32,
        minute: st.minute as u32,
        second: st.second as u32,
    }
}

/// UTC fallback on non-Windows targets (no extra dependency for a clock).
#[cfg(not(windows))]
fn local_time() -> LocalTime {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let sod = secs % 86_400;
    let weekday = ((days + 4).rem_euclid(7)) as u32; // 1970-01-01 was a Thursday.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = (y + if month <= 2 { 1 } else { 0 }) as u32;
    LocalTime {
        year,
        month,
        day,
        weekday,
        hour: (sod / 3600) as u32,
        minute: (sod % 3600 / 60) as u32,
        second: (sod % 60) as u32,
    }
}

const WEEKDAYS_FR: [&str; 7] = [
    "dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi",
];
const MONTHS_FR: [&str; 12] = [
    "janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre",
    "décembre",
];

fn french_date(t: &LocalTime) -> String {
    let weekday = WEEKDAYS_FR[(t.weekday as usize) % 7];
    let month = MONTHS_FR[(t.month.saturating_sub(1) as usize).min(11)];
    format!("{} {} {} {}", weekday, t.day, month, t.year)
}

enum StartRow {
    Full(String),
    Pair(String, String),
    Single(String),
}

fn start_widget_height(id: &str) -> f32 {
    match id {
        "clock" => 84.0,
        "notes" => 104.0,
        "quick_links" => 156.0,
        _ => 140.0,
    }
}

/// Turn the ordered widget settings into rows: `clock` and `notes` always span
/// the full width; the other widgets pair two by two, the odd one out spanning
/// the full row alone. In a narrow viewport everything is stacked.
fn build_start_rows(
    widgets: &[burnst_core::WidgetConfig],
    single_column: bool,
) -> Vec<StartRow> {
    let mut rows = Vec::new();
    let mut pending: Vec<String> = Vec::new();
    fn flush(pending: &mut Vec<String>, rows: &mut Vec<StartRow>) {
        let mut it = pending.drain(..);
        while let Some(first) = it.next() {
            match it.next() {
                Some(second) => rows.push(StartRow::Pair(first, second)),
                None => rows.push(StartRow::Single(first)),
            }
        }
    }
    for widget in widgets
        .iter()
        .filter(|w| w.enabled && WIDGET_IDS.contains(&w.id.as_str()))
    {
        if matches!(widget.id.as_str(), "clock" | "notes") {
            flush(&mut pending, &mut rows);
            rows.push(StartRow::Full(widget.id.clone()));
        } else {
            pending.push(widget.id.clone());
        }
    }
    flush(&mut pending, &mut rows);
    if single_column {
        let mut stacked = Vec::new();
        for row in rows {
            match row {
                StartRow::Full(id) | StartRow::Single(id) => stacked.push(StartRow::Full(id)),
                StartRow::Pair(a, b) => {
                    stacked.push(StartRow::Full(a));
                    stacked.push(StartRow::Full(b));
                }
            }
        }
        return stacked;
    }
    rows
}

fn start_card_radius(palette: &Palette) -> u8 {
    (palette.radius + 2.0).clamp(9.0, 14.0) as u8
}

/// Paint the card shell and register its interaction. Returns (clicked, hovered).
fn paint_start_card(
    ui: &mut Ui,
    rect: Rect,
    palette: &Palette,
    clickable: bool,
    id_salt: &str,
) -> (bool, bool) {
    let sense = if clickable { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(rect, ui.scope_id().with(("burnst_start_card", id_salt)), sense);
    let hovered = clickable && resp.hovered();
    let radius = start_card_radius(palette);
    let painter = ui.painter();
    painter.rect_filled(rect, radius, palette.card());
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(
            1.0,
            if hovered {
                with_alpha(palette.accent, 130)
            } else {
                palette.separator()
            },
        ),
        StrokeKind::Inside,
    );
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    (resp.clicked(), hovered)
}

/// Card caption: quiet label left, optional context right. No decorative dots.
fn card_header(
    painter: &egui::Painter,
    rect: Rect,
    palette: &Palette,
    title: &str,
    right: Option<&str>,
) {
    let y = rect.top() + 21.0;
    painter.text(
        Pos2::new(rect.left() + 18.0, y),
        Align2::LEFT_CENTER,
        title,
        semibold(11.5),
        with_alpha(palette.text, 225),
    );
    if let Some(right) = right {
        let text = truncate(painter, right, font(10.4), rect.width() * 0.55, palette.text_muted);
        painter.text(
            Pos2::new(rect.right() - 18.0, y),
            Align2::RIGHT_CENTER,
            text,
            font(10.4),
            palette.text_muted,
        );
    }
}

// ───────────────────────────── Start widgets ─────────────────────────────

fn paint_clock(ui: &mut Ui, rect: Rect, palette: &Palette) {
    paint_start_card(ui, rect, palette, false, "clock");
    let t = local_time();
    let painter = ui.painter();
    let cy = rect.center().y;
    let time = format!("{:02}:{:02}", t.hour, t.minute);
    let time_f = crate::widgets::mono(34.0);
    let base_f = rect.left() + 20.0;
    let time_w = painter.layout_no_wrap(time.clone(), time_f.clone(), palette.text).size().x;
    painter.text(Pos2::new(base_f, cy + 1.0), Align2::LEFT_CENTER, time, time_f, palette.text);
    painter.text(
        Pos2::new(base_f + time_w + 6.0, cy + 9.0),
        Align2::LEFT_CENTER,
        format!("{:02}", t.second),
        crate::widgets::mono(13.0),
        palette.accent,
    );
    let date = french_date(&t);
    painter.text(
        Pos2::new(rect.right() - 20.0, cy - 8.0),
        Align2::RIGHT_CENTER,
        date,
        semibold(13.0),
        with_alpha(palette.text, 232),
    );
    painter.text(
        Pos2::new(rect.right() - 20.0, cy + 11.0),
        Align2::RIGHT_CENTER,
        "Heure locale",
        font(10.4),
        palette.text_muted,
    );
}

fn paint_quick_links(ui: &mut Ui, rect: Rect, palette: &Palette, actions: &mut Vec<PageAction>) {
    paint_start_card(ui, rect, palette, false, "quick_links");
    {
        let painter = ui.painter();
        card_header(painter, rect, palette, "Liens rapides", Some("6 raccourcis"));
    }
    let cols = 2usize;
    let rows = 3usize;
    let gap = 7.0;
    let left = rect.left() + 12.0;
    let top = rect.top() + 38.0;
    let grid_w = rect.width() - 24.0;
    let grid_h = rect.bottom() - 12.0 - top;
    let tile_w = (grid_w - gap * (cols as f32 - 1.0)) / cols as f32;
    let tile_h = (grid_h - gap * (rows as f32 - 1.0)) / rows as f32;
    let radius = 8u8;
    for (index, (name, host, url)) in SHORTCUTS.iter().enumerate() {
        let col = index % cols;
        let row = index / cols;
        let tile = Rect::from_min_size(
            Pos2::new(left + col as f32 * (tile_w + gap), top + row as f32 * (tile_h + gap)),
            Vec2::new(tile_w, tile_h),
        );
        let resp = ui.interact(tile, ui.scope_id().with(("burnst_quick_link", index)), Sense::click());
        let hovered = resp.hovered();
        let painter = ui.painter();
        painter.rect_filled(tile, radius, if hovered { palette.surface_hover } else { palette.well() });
        if hovered {
            painter.rect_stroke(tile, radius, Stroke::new(1.0, with_alpha(palette.accent, 140)), StrokeKind::Inside);
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let disc_c = Pos2::new(tile.left() + 21.0, tile.center().y);
        let disc_r = Rect::from_center_size(disc_c, Vec2::splat(22.0));
        painter.rect_filled(disc_r, 5u8, host_color(host, palette.dark));
        let letter = host
            .chars()
            .find(|c| c.is_alphanumeric())
            .unwrap_or('b')
            .to_uppercase()
            .next()
            .unwrap_or('B');
        painter.text(disc_c, Align2::CENTER_CENTER, letter.to_string(), bold(10.5), Color32::from_rgb(18, 12, 8));
        let text_x = tile.left() + 42.0;
        let max_w = (tile.width() - 50.0).max(20.0);
        let name_text = truncate(painter, name, semibold(11.5), max_w, palette.text);
        let host_text = truncate(painter, host, font(9.4), max_w, palette.text_muted);
        painter.text(Pos2::new(text_x, tile.center().y - 7.0), Align2::LEFT_CENTER, name_text, semibold(11.5), palette.text);
        painter.text(Pos2::new(text_x, tile.center().y + 8.0), Align2::LEFT_CENTER, host_text, font(9.4), palette.text_muted);
        if resp.clicked() {
            actions.push(PageAction::Go((*url).to_string()));
        }
    }
}

fn paint_shield_widget(
    ui: &mut Ui,
    rect: Rect,
    palette: &Palette,
    state: &BurnstUi,
    actions: &mut Vec<PageAction>,
) {
    let (clicked, hovered) = paint_start_card(ui, rect, palette, true, "shield");
    let painter = ui.painter();
    let stats = state.shield.stats();
    let rules = stats.network_rules + stats.exception_rules;
    let active = state.shield_active();
    let header_right = if !active {
        "Désactivé"
    } else if state.shield_loading && rules == 0 {
        "Chargement…"
    } else {
        "Actif"
    };
    card_header(painter, rect, palette, "Bouclier", Some(header_right));

    let big = if state.shield_loading && rules == 0 {
        "…".to_string()
    } else {
        crate::compact_count(rules)
    };
    let big_y = rect.center().y + 10.0;
    let big_f = crate::widgets::mono(28.0);
    let big_w = painter.layout_no_wrap(big.clone(), big_f.clone(), palette.text).size().x;
    painter.text(Pos2::new(rect.left() + 18.0, big_y), Align2::LEFT_CENTER, big, big_f, palette.text);
    painter.text(
        Pos2::new(rect.left() + 26.0 + big_w, big_y + 6.0),
        Align2::LEFT_CENTER,
        "règles",
        font(11.2),
        palette.text_muted,
    );
    let sub = format!("{} listes · {} filtres cosmétiques", stats.lists, stats.cosmetic_rules);
    let sub = truncate(painter, &sub, font(10.3), (rect.width() - 36.0 - 56.0).max(80.0), palette.text_muted);
    painter.text(
        Pos2::new(rect.left() + 18.0, rect.bottom() - 18.0),
        Align2::LEFT_CENTER,
        sub,
        font(10.3),
        palette.text_muted,
    );
    let link_color = if hovered { palette.accent } else { with_alpha(palette.accent, 215) };
    painter.text(
        Pos2::new(rect.right() - 18.0, rect.bottom() - 18.0),
        Align2::RIGHT_CENTER,
        "Ouvrir →",
        semibold(10.8),
        link_color,
    );
    if clicked {
        actions.push(PageAction::OpenPanel(SidePanel::Shield));
    }
}

fn paint_bookmarks_widget(
    ui: &mut Ui,
    rect: Rect,
    palette: &Palette,
    state: &BurnstUi,
    actions: &mut Vec<PageAction>,
) {
    paint_start_card(ui, rect, palette, false, "bookmarks");
    {
        let painter = ui.painter();
        let total = state.bookmarks.bookmarks.len();
        let right = format!("{total} enregistré{}", if total > 1 { "s" } else { "" });
        card_header(painter, rect, palette, "Favoris", Some(&right));
    }
    let entries = state.bookmarks.recent(2);
    if entries.is_empty() {
        let painter = ui.painter();
        let y = rect.top() + 58.0;
        painter.text(
            Pos2::new(rect.left() + 18.0, y),
            Align2::LEFT_CENTER,
            "Aucun favori pour l'instant.",
            semibold(12.5),
            palette.text,
        );
        painter.text(
            Pos2::new(rect.left() + 18.0, y + 20.0),
            Align2::LEFT_CENTER,
            "Ctrl+D sur une page pour l'enregistrer ici.",
            font(11.2),
            palette.text_muted,
        );
    } else {
        let row_h = 27.0;
        let top = rect.top() + 34.0;
        for (index, entry) in entries.iter().enumerate() {
            let row = Rect::from_min_size(
                Pos2::new(rect.left() + 10.0, top + index as f32 * row_h),
                Vec2::new(rect.width() - 20.0, row_h - 3.0),
            );
            let resp = ui.interact(row, ui.scope_id().with(("burnst_bm_widget", entry.id)), Sense::click());
            let hovered = resp.hovered();
            let painter = ui.painter();
            if hovered {
                painter.rect_filled(row, 8u8, palette.well());
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            draw_icon(
                painter,
                Rect::from_center_size(Pos2::new(row.left() + 15.0, row.center().y), Vec2::splat(12.0)),
                if entry.pinned { Icon::StarFilled } else { Icon::Star },
                if entry.pinned { palette.accent } else { palette.text_muted },
            );
            let title = truncate(
                painter,
                &entry.display_title(),
                semibold(11.0),
                (row.width() - 76.0).max(40.0),
                palette.text,
            );
            painter.text(Pos2::new(row.left() + 28.0, row.center().y), Align2::LEFT_CENTER, title, semibold(11.0), palette.text);
            let folder = truncate(painter, &entry.folder, font(9.0), 44.0, palette.text_muted);
            painter.text(Pos2::new(row.right() - 8.0, row.center().y), Align2::RIGHT_CENTER, folder, font(9.0), palette.text_muted);
            if resp.clicked() {
                actions.push(PageAction::Go(entry.url.clone()));
            }
        }
    }
    // Footer link: open the full bookmarks panel.
    let painter = ui.painter().clone();
    let link_font = semibold(10.5);
    let link_text = "Gérer les favoris →";
    let link_w = painter.layout_no_wrap(link_text.to_string(), link_font.clone(), palette.accent).size().x;
    let link_rect = Rect::from_min_size(
        Pos2::new(rect.right() - 14.0 - link_w - 6.0, rect.bottom() - 28.0),
        Vec2::new(link_w + 12.0, 20.0),
    );
    let resp = ui.interact(link_rect, ui.scope_id().with("burnst_bm_widget_manage"), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(link_rect, 6u8, with_alpha(palette.accent, 24));
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    ui.painter().text(
        link_rect.center(),
        Align2::CENTER_CENTER,
        link_text,
        link_font,
        if resp.hovered() { palette.accent } else { with_alpha(palette.accent, 215) },
    );
    if resp.clicked() {
        actions.push(PageAction::OpenPanel(SidePanel::Bookmarks));
    }
}

fn paint_notes_widget(ui: &mut Ui, rect: Rect, palette: &Palette, state: &mut BurnstUi) {
    paint_start_card(ui, rect, palette, false, "notes");
    {
        let painter = ui.painter();
        card_header(painter, rect, palette, "Note rapide", Some("Enregistrée automatiquement"));
    }
    let inner = Rect::from_min_max(
        Pos2::new(rect.left() + 12.0, rect.top() + 34.0),
        Pos2::new(rect.right() - 12.0, rect.bottom() - 10.0),
    );
    let radius = (palette.radius + 1.0).clamp(8.0, 14.0) as u8;
    {
        let painter = ui.painter();
        painter.rect_filled(inner, radius, palette.well());
        painter.rect_stroke(inner, radius, Stroke::new(1.0, palette.border), StrokeKind::Inside);
    }
    let editor_rect = inner.shrink2(Vec2::new(4.0, 2.0));
    let mut changed = false;
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(editor_rect)
            .layout(egui::Layout::top_down(egui::Align::LEFT))
            .id_salt("burnst_notes_editor"),
    );
    egui::ScrollArea::vertical()
        .id_salt("burnst_notes_scroll")
        .max_height(editor_rect.height())
        .show(&mut child, |ui| {
            let resp = TextEdit::multiline(&mut state.settings.appearance.quick_note)
                .id(ui.scope_id().with("burnst_quick_note"))
                .frame(Frame::NONE)
                .margin(Margin::symmetric(4, 4))
                .font(font(12.0))
                .text_color(palette.text)
                .hint_text(
                    RichText::new("Idées, tâches, liens… notés ici sans quitter l'onglet.")
                        .color(with_alpha(palette.text_muted, 170)),
                )
                .desired_width(f32::INFINITY)
                .desired_rows(2)
                .show(ui);
            changed = resp.response.changed();
        });
    if changed {
        state.queue_settings_save();
    }
}

fn paint_tor_widget(
    ui: &mut Ui,
    rect: Rect,
    palette: &Palette,
    state: &BurnstUi,
    actions: &mut Vec<PageAction>,
) {
    let (clicked, hovered) = paint_start_card(ui, rect, palette, true, "tor");
    let painter = ui.painter();
    let info = state.tor.info.as_ref();
    let socks = info.map(|i| i.socks_reachable).unwrap_or(false);
    let routed = state.settings.tor.enabled;
    let busy = state.tor.busy();
    let header_right = if busy {
        "Vérification…"
    } else if routed {
        "Routage actif"
    } else {
        "Inactif"
    };
    card_header(painter, rect, palette, "Réseau Tor", Some(header_right));
    let title = if socks {
        "Démon Tor joignable"
    } else if busy {
        "Recherche d'un démon Tor…"
    } else {
        "Aucun démon Tor détecté"
    };
    painter.text(
        Pos2::new(rect.left() + 18.0, rect.top() + 56.0),
        Align2::LEFT_CENTER,
        title,
        semibold(14.0),
        palette.text,
    );
    let host_port = format!("{}:{}", state.settings.tor.host, state.settings.tor.port);
    let detail = if socks {
        match (info.and_then(|i| i.bootstrapped), info.map(|i| i.control_reachable).unwrap_or(false)) {
            (Some(percent), _) => format!("Bootstrap {percent} % · SOCKS {host_port}"),
            (None, true) => format!("Port de contrôle actif · SOCKS {host_port}"),
            (None, false) => format!("SOCKS {host_port} · contrôle inactif"),
        }
    } else {
        format!("SOCKS {host_port} · cliquez pour configurer et vous connecter")
    };
    let detail = truncate(painter, &detail, font(10.5), rect.width() - 36.0, palette.text_muted);
    painter.text(
        Pos2::new(rect.left() + 18.0, rect.top() + 78.0),
        Align2::LEFT_CENTER,
        detail,
        font(10.5),
        palette.text_muted,
    );
    let link_color = if hovered { palette.accent } else { with_alpha(palette.accent, 215) };
    painter.text(
        Pos2::new(rect.right() - 16.0, rect.bottom() - 18.0),
        Align2::RIGHT_CENTER,
        "Configurer Tor →",
        semibold(10.5),
        link_color,
    );
    if clicked {
        actions.push(PageAction::OpenPanel(SidePanel::Tor));
    }
}

fn paint_start_widget(
    ui: &mut Ui,
    id: &str,
    rect: Rect,
    palette: &Palette,
    state: &mut BurnstUi,
    actions: &mut Vec<PageAction>,
) {
    match id {
        "clock" => paint_clock(ui, rect, palette),
        "quick_links" => paint_quick_links(ui, rect, palette, actions),
        "shield" => paint_shield_widget(ui, rect, palette, state, actions),
        "bookmarks" => paint_bookmarks_widget(ui, rect, palette, state, actions),
        "notes" => paint_notes_widget(ui, rect, palette, state),
        "tor" => paint_tor_widget(ui, rect, palette, state, actions),
        _ => {}
    }
}

fn draw_start_page(
    ui: &mut Ui,
    state: &mut BurnstUi,
    palette: &Palette,
    actions: &mut Vec<PageAction>,
) {
    let rect = ui.available_rect_before_wrap();
    let _ = ui.allocate_exact_size(rect.size(), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0u8, palette.bg);

    // One crafted ember hairline along the top — the only colour on the page.
    painter.rect_filled(
        Rect::from_min_size(rect.left_top(), Vec2::new(rect.width(), 1.5)),
        0u8,
        with_alpha(palette.accent, if palette.dark { 110 } else { 80 }),
    );

    let cx = rect.center().x;
    let content_w = (rect.width() - 64.0).clamp(320.0, 760.0);
    let single_column = rect.width() < 720.0;
    let rows = build_start_rows(&state.settings.appearance.new_tab_widgets, single_column);
    let top = rect.top()
        + (rect.height() * 0.05).clamp(16.0, 46.0)
        + if rows.is_empty() {
            (rect.height() * 0.16).min(120.0)
        } else {
            0.0
        };

    // ── Brand lockup ──
    let burn = painter.layout_no_wrap("burn".into(), bold(31.0), palette.text);
    let st = painter.layout_no_wrap(".st".into(), bold(31.0), palette.accent);
    let badge_w = 30.0;
    let badge_gap = 10.0;
    let total_w = badge_w + badge_gap + burn.size().x + st.size().x;
    let start_x = cx - total_w * 0.5;
    let lockup_h = burn.size().y.max(badge_w);
    let badge = Rect::from_center_size(Pos2::new(start_x + badge_w * 0.5, top + lockup_h * 0.5), Vec2::splat(badge_w));
    crate::icons::draw_brand_mark(&painter, badge, palette);
    let text_x = start_x + badge_w + badge_gap;
    let text_y = top + (lockup_h - burn.size().y) * 0.5;
    let burn_w = burn.size().x;
    painter.galley(Pos2::new(text_x, text_y), burn, palette.text);
    painter.galley(Pos2::new(text_x + burn_w, text_y), st, palette.accent);

    let tagline = "Le web, sans le gras.";
    painter.text(
        Pos2::new(cx, top + lockup_h + 15.0),
        Align2::CENTER_CENTER,
        tagline,
        font(12.8),
        palette.text_muted,
    );

    // ── Search / address field (flat, hairline, ember on focus) ──
    let search_w = content_w.min(600.0);
    let search_rect = Rect::from_center_size(Pos2::new(cx, top + 106.0), Vec2::new(search_w, 48.0));
    let search_id = ui.scope_id().with("burnst_start_search");
    let search_resp = ui.interact(search_rect, search_id, Sense::click());
    let hovered = search_resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::Text);
    }
    let search_r = 10u8;
    painter.rect_filled(search_rect, search_r, palette.surface);
    painter.rect_stroke(
        search_rect,
        search_r,
        Stroke::new(
            if hovered { 1.4 } else { 1.0 },
            if hovered { with_alpha(palette.accent, 200) } else { palette.separator() },
        ),
        StrokeKind::Inside,
    );
    let icon_center = Pos2::new(search_rect.left() + 24.0, search_rect.center().y);
    draw_icon(
        &painter,
        Rect::from_center_size(icon_center, Vec2::splat(17.0)),
        Icon::Search,
        if hovered { palette.accent } else { palette.text_muted },
    );
    painter.text(
        Pos2::new(search_rect.left() + 44.0, search_rect.center().y),
        Align2::LEFT_CENTER,
        "Rechercher ou saisir une adresse",
        font(13.0),
        palette.text_muted,
    );
    let hint = "Ctrl L";
    let hint_f = crate::widgets::mono(10.5);
    let hg = painter.layout_no_wrap(hint.into(), hint_f.clone(), with_alpha(palette.text_muted, 200));
    let hint_rect = Rect::from_min_size(
        Pos2::new(search_rect.right() - 16.0 - hg.size().x - 16.0, search_rect.center().y - 10.0),
        Vec2::new(hg.size().x + 16.0, 20.0),
    );
    painter.rect_filled(hint_rect, 5u8, palette.well());
    painter.rect_stroke(hint_rect, 5u8, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
    painter.text(hint_rect.center(), Align2::CENTER_CENTER, hint, hint_f, with_alpha(palette.text_muted, 220));
    if search_resp.clicked() {
        chrome::focus_address(ui.ctx());
    }

    // ── Widget grid ──
    let gap = 10.0;
    let grid_left = cx - content_w * 0.5;
    let col_w = (content_w - gap) * 0.5;
    let mut y = top + 150.0;
    for row in &rows {
        match row {
            StartRow::Full(id) => {
                let h = start_widget_height(id);
                let r = Rect::from_min_size(Pos2::new(grid_left, y), Vec2::new(content_w, h));
                paint_start_widget(ui, id, r, palette, state, actions);
                y += h + gap;
            }
            StartRow::Pair(a, b) => {
                let h = start_widget_height(a).max(start_widget_height(b));
                let ra = Rect::from_min_size(Pos2::new(grid_left, y), Vec2::new(col_w, h));
                let rb = Rect::from_min_size(Pos2::new(grid_left + col_w + gap, y), Vec2::new(col_w, h));
                paint_start_widget(ui, a, ra, palette, state, actions);
                paint_start_widget(ui, b, rb, palette, state, actions);
                y += h + gap;
            }
            StartRow::Single(id) => {
                let h = start_widget_height(id);
                let r = Rect::from_min_size(Pos2::new(grid_left, y), Vec2::new(content_w, h));
                paint_start_widget(ui, id, r, palette, state, actions);
                y += h + gap;
            }
        }
    }

    // ── Footer ──
    let footer_y = rect.bottom() - 17.0;
    if y + 2.0 < footer_y - 8.0 {
        let footer = "Burn.st 0.1.0 · aperçu de l'interface — le rendu des pages réelles est assuré par Servo dans l'application complète.";
        let footer_text = truncate(&painter, footer, font(10.0), rect.width() - 40.0, palette.text_muted);
        painter.text(
            Pos2::new(cx, footer_y),
            Align2::CENTER_CENTER,
            footer_text,
            font(10.0),
            with_alpha(palette.text_muted, 200),
        );
    }
}

// ───────────────────────────── Anti-phishing pages ─────────────────────────────

fn page_button(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    fill: Option<Color32>,
    palette: &Palette,
    id_salt: &str,
) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(("burnst_page_btn", id_salt)), Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter();
    if let Some(fill) = fill {
        let bg = if hovered { mix(fill, Color32::WHITE, 0.14) } else { fill };
        painter.rect_filled(rect, 11u8, bg);
        painter.text(rect.center(), Align2::CENTER_CENTER, label, semibold(12.5), palette.accent_text);
    } else {
        painter.rect_filled(rect, 11u8, if hovered { palette.surface_hover } else { palette.well() });
        painter.rect_stroke(rect, 11u8, Stroke::new(1.0, palette.border), StrokeKind::Inside);
        painter.text(rect.center(), Align2::CENTER_CENTER, label, semibold(12.5), palette.text);
    }
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

struct PhishPageSpec<'a> {
    tone: Color32,
    badge: String,
    title: &'a str,
    advice: String,
    target: &'a str,
    report: &'a PhishReport,
    /// (label, interaction id salt) of the accent-coloured action.
    primary: (&'a str, &'a str),
    /// Optional neutral secondary action.
    secondary: Option<(&'a str, &'a str)>,
}

/// Paint the centred warning card shared by the warn interstitial and the
/// phishing block page. Returns (primary clicked, secondary clicked).
fn draw_phish_report_page(ui: &mut Ui, palette: &Palette, spec: &PhishPageSpec) -> (bool, bool) {
    let rect = ui.available_rect_before_wrap();
    let _ = ui.allocate_exact_size(rect.size(), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0u8, palette.bg);
    painter.rect_filled(
        Rect::from_min_size(rect.left_top(), Vec2::new(rect.width(), 1.5)),
        0u8,
        with_alpha(spec.tone, 120),
    );

    let card_w = (rect.width() - 56.0).clamp(340.0, 620.0);
    let inner_w = card_w - 48.0;
    let title_galley = painter.layout(spec.title.to_string(), semibold(21.0), palette.text, inner_w);
    let title_h = title_galley.size().y;
    let advice_galley = painter.layout(
        spec.advice.clone(),
        font(11.5),
        with_alpha(palette.text, 225),
        inner_w,
    );
    let advice_h = advice_galley.size().y;
    let reasons: Vec<&burnst_guard::phishing::Finding> = spec.report.reasons.iter().take(5).collect();

    let pad_top = 26.0;
    let badge_h = 24.0;
    let gap_badge_title = 14.0;
    let gap_title_host = 10.0;
    let host_line = 20.0;
    let url_line = 18.0;
    let gap_url_reasons = 14.0;
    let reason_line = 19.0;
    let gap_reasons_advice = 14.0;
    let gap_advice_buttons = 20.0;
    let button_h = 40.0;
    let pad_bottom = 24.0;
    let reason_count = reasons.len().max(1);
    let card_h = pad_top
        + badge_h
        + gap_badge_title
        + title_h
        + gap_title_host
        + host_line
        + url_line
        + gap_url_reasons
        + reason_count as f32 * reason_line
        + gap_reasons_advice
        + advice_h
        + gap_advice_buttons
        + button_h
        + pad_bottom;
    let card_top = rect.top() + ((rect.height() - card_h) * 0.5 - 26.0).max(78.0);
    let card = Rect::from_min_size(Pos2::new(rect.center().x - card_w * 0.5, card_top), Vec2::new(card_w, card_h));

    let radius = (palette.radius + 8.0).clamp(14.0, 26.0) as u8;
    painter.rect_filled(
        card.translate(Vec2::new(0.0, 6.0)),
        radius,
        with_alpha(Color32::BLACK, if palette.dark { 80 } else { 26 }),
    );
    painter.rect_filled(card, radius, mix(palette.card(), spec.tone, 0.05));
    painter.rect_stroke(card, radius, Stroke::new(1.2, with_alpha(spec.tone, 130)), StrokeKind::Inside);

    // Shield emblem floating above the card.
    let disc = Pos2::new(rect.center().x, card.top() - 44.0);
    painter.circle_filled(disc, 38.0, mix(palette.bg, spec.tone, 0.20));
    painter.circle_stroke(disc, 38.0, Stroke::new(1.5, with_alpha(spec.tone, 160)));
    draw_icon(&painter, Rect::from_center_size(disc, Vec2::splat(34.0)), Icon::Shield, spec.tone);

    let left = card.left() + 24.0;
    let mut y = card.top() + pad_top;

    // Score badge + signature.
    let badge_font = semibold(10.5);
    let badge_w = painter
        .layout_no_wrap(spec.badge.clone(), badge_font.clone(), spec.tone)
        .size()
        .x
        + 20.0;
    let badge = Rect::from_min_size(Pos2::new(left, y), Vec2::new(badge_w, badge_h));
    painter.rect_filled(badge, 12u8, with_alpha(spec.tone, 36));
    painter.text(badge.center(), Align2::CENTER_CENTER, spec.badge.clone(), badge_font, spec.tone);
    painter.text(
        Pos2::new(card.right() - 24.0, badge.center().y),
        Align2::RIGHT_CENTER,
        "Burn.st · Sécurité",
        font(10.0),
        palette.text_muted,
    );
    y += badge_h + gap_badge_title;

    // Title.
    painter.galley(Pos2::new(left, y), title_galley, palette.text);
    y += title_h + gap_title_host;

    // Host and full URL.
    let mut host = spec.report.host.clone();
    if let Some(unicode) = &spec.report.unicode_host {
        if unicode != &spec.report.host {
            host.push_str(&format!("  ({unicode})"));
        }
    }
    let host_text = truncate(&painter, &host, semibold(13.0), inner_w, palette.text);
    painter.text(
        Pos2::new(left, y + host_line * 0.5),
        Align2::LEFT_CENTER,
        host_text,
        semibold(13.0),
        palette.text,
    );
    y += host_line;
    let url_text = truncate(&painter, spec.target, font(10.5), inner_w, palette.text_muted);
    painter.text(
        Pos2::new(left, y + url_line * 0.5),
        Align2::LEFT_CENTER,
        url_text,
        font(10.5),
        palette.text_muted,
    );
    y += url_line + gap_url_reasons;

    // Weighted reasons.
    if reasons.is_empty() {
        painter.text(
            Pos2::new(left, y + reason_line * 0.5),
            Align2::LEFT_CENTER,
            "Aucun détail supplémentaire.",
            font(11.0),
            palette.text_muted,
        );
    } else {
        for finding in &reasons {
            let weight_font = semibold(10.5);
            let weight_text = format!("+{}", finding.weight);
            let weight_w = painter
                .layout_no_wrap(weight_text.clone(), weight_font.clone(), spec.tone)
                .size()
                .x;
            painter.text(
                Pos2::new(left, y + reason_line * 0.5),
                Align2::LEFT_CENTER,
                weight_text,
                weight_font,
                spec.tone,
            );
            let msg = truncate(
                &painter,
                &finding.message,
                font(11.0),
                (inner_w - weight_w - 10.0).max(60.0),
                palette.text,
            );
            painter.text(
                Pos2::new(left + weight_w + 8.0, y + reason_line * 0.5),
                Align2::LEFT_CENTER,
                msg,
                font(11.0),
                palette.text,
            );
            y += reason_line;
        }
    }
    y += gap_reasons_advice;

    // Advice paragraph.
    painter.galley(Pos2::new(left, y), advice_galley, with_alpha(palette.text, 225));

    // Buttons.
    let buttons_y = card.bottom() - pad_bottom - button_h;
    let (primary_label, primary_id) = spec.primary;
    let primary_w = (painter
        .layout_no_wrap(primary_label.to_string(), semibold(12.5), palette.accent_text)
        .size()
        .x
        + 44.0)
        .max(148.0);
    let primary_rect = Rect::from_min_size(Pos2::new(left, buttons_y), Vec2::new(primary_w, button_h));
    let primary_clicked = page_button(ui, primary_rect, primary_label, Some(palette.accent), palette, primary_id);
    let mut secondary_clicked = false;
    if let Some((secondary_label, secondary_id)) = spec.secondary {
        let secondary_rect = Rect::from_min_size(
            Pos2::new(primary_rect.right() + 10.0, buttons_y),
            Vec2::new((inner_w - primary_w - 10.0).max(120.0), button_h),
        );
        secondary_clicked = page_button(ui, secondary_rect, secondary_label, None, palette, secondary_id);
    }
    (primary_clicked, secondary_clicked)
}

fn draw_phish_warn_page(
    ui: &mut Ui,
    palette: &Palette,
    target: &str,
    report: &PhishReport,
    actions: &mut Vec<PageAction>,
) {
    let dangerous = report.level == RiskLevel::Dangerous;
    let tone = if dangerous { palette.danger } else { palette.warning };
    let title = if dangerous {
        "Ce site ressemble à une tentative d'hameçonnage"
    } else {
        "Ce site présente des signaux suspects"
    };
    let advice = if dangerous {
        "Ne saisissez ni mot de passe, ni numéro de carte, ni code de vérification sur cette page. Un service légitime ne demande jamais vos identifiants par un lien reçu."
    } else {
        "Vérifiez l'adresse et l'identité du site avant de saisir des informations personnelles. En cas de doute, revenez en sécurité."
    };
    let spec = PhishPageSpec {
        tone,
        badge: format!("{} / 100 · {}", report.score, report.level.label_fr()),
        title,
        advice: advice.to_string(),
        target,
        report,
        primary: ("Retour en sécurité", "phish_back"),
        secondary: Some(("Continuer quand même", "phish_continue")),
    };
    let (back, proceed) = draw_phish_report_page(ui, palette, &spec);
    if back {
        actions.push(PageAction::PhishWarnDismiss);
    }
    if proceed {
        actions.push(PageAction::PhishWarnContinue(target.to_string()));
    }
}

fn draw_phish_blocked_page(
    ui: &mut Ui,
    palette: &Palette,
    url: &str,
    report: &PhishReport,
    actions: &mut Vec<PageAction>,
) {
    let tone = if report.level == RiskLevel::Dangerous {
        palette.danger
    } else {
        palette.warning
    };
    let spec = PhishPageSpec {
        tone,
        badge: format!("{} / 100 · {}", report.score, report.level.label_fr()),
        title: "Site bloqué par la protection anti-hameçonnage",
        advice: "La protection anti-hameçonnage est réglée sur « Bloquer » dans le panneau Sécurité. Vous pouvez revenir en arrière ou modifier ce réglage.".to_string(),
        target: url,
        report,
        primary: ("Retour", "phish_blocked_back"),
        secondary: Some(("Panneau Sécurité", "phish_blocked_panel")),
    };
    let (back, open_panel) = draw_phish_report_page(ui, palette, &spec);
    if back {
        actions.push(PageAction::PhishBlockedBack);
    }
    if open_panel {
        actions.push(PageAction::OpenPanel(SidePanel::Security));
    }
}

// ───────────────────────────── Simulated pages ─────────────────────────────

fn draw_blocked_page(ui: &mut Ui, palette: &Palette, url: &str, rule: &str) {
    let rect = ui.available_rect_before_wrap();
    let _ = ui.allocate_exact_size(rect.size(), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0u8, palette.bg);
    painter.rect_filled(
        Rect::from_min_size(rect.left_top(), Vec2::new(rect.width(), 1.5)),
        0u8,
        with_alpha(palette.danger, 120),
    );
    let cx = rect.center().x;
    let cy = rect.center().y - 30.0;
    let disc = Pos2::new(cx, cy - 70.0);
    painter.circle_filled(disc, 40.0, with_alpha(palette.danger, 24));
    painter.circle_stroke(disc, 40.0, Stroke::new(1.5, with_alpha(palette.danger, 150)));
    draw_icon(&painter, Rect::from_center_size(disc, Vec2::splat(40.0)), Icon::Shield, palette.danger);
    painter.text(
        Pos2::new(cx, cy + 6.0),
        Align2::CENTER_CENTER,
        "Ce site a été bloqué par le Bouclier Burn.st",
        semibold(22.0),
        palette.text,
    );
    let host = burnst_shield::host_from_url(url).unwrap_or_else(|| url.to_string());
    painter.text(
        Pos2::new(cx, cy + 38.0),
        Align2::CENTER_CENTER,
        host,
        font(14.0),
        palette.text_muted,
    );
    let detail = format!("Règle correspondante : {rule}");
    let detail = truncate(&painter, &detail, font(11.5), rect.width() - 100.0, palette.warning);
    painter.text(Pos2::new(cx, cy + 64.0), Align2::CENTER_CENTER, detail, font(11.5), palette.warning);
    painter.text(
        Pos2::new(cx, cy + 104.0),
        Align2::CENTER_CENTER,
        "Vous pouvez désactiver le bouclier pour ce site ou changer de niveau dans le panneau Bouclier.",
        font(11.5),
        palette.text_muted,
    );
}

fn draw_site_page(ui: &mut Ui, palette: &Palette, url: &str, title: &str) {
    let rect = ui.available_rect_before_wrap();
    let _ = ui.allocate_exact_size(rect.size(), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0u8, palette.bg);
    let host = burnst_shield::host_from_url(url).unwrap_or_else(|| "page locale".into());
    let tint = host_color(&host, palette.dark);
    painter.rect_filled(
        Rect::from_min_size(rect.left_top(), Vec2::new(rect.width(), 1.5)),
        0u8,
        with_alpha(tint, 120),
    );

    let content_w = rect.width().min(760.0) - 48.0;
    let left = rect.center().x - content_w * 0.5;
    let mut y = rect.top() + 36.0;

    // Site chip.
    let disc = Pos2::new(left + 13.0, y + 14.0);
    let disc_rect = Rect::from_center_size(disc, Vec2::splat(26.0));
    painter.rect_filled(disc_rect, 6u8, tint);
    let letter = host.chars().find(|c| c.is_alphanumeric()).unwrap_or('b').to_uppercase().next().unwrap_or('B');
    painter.text(disc, Align2::CENTER_CENTER, letter.to_string(), bold(12.0), Color32::from_rgb(18, 12, 8));
    painter.text(Pos2::new(left + 36.0, y + 14.0), Align2::LEFT_CENTER, host, semibold(12.0), palette.text_muted);
    y += 44.0;

    // Title, wrapped.
    let title_galley = painter.layout(title.to_string(), bold(30.0), palette.text, content_w);
    let title_h = title_galley.size().y;
    painter.galley(Pos2::new(left, y), title_galley, palette.text);
    y += title_h + 10.0;

    let meta = "Aperçu de démonstration · page simulée par burnst-preview";
    painter.text(Pos2::new(left, y + 8.0), Align2::LEFT_CENTER, meta, font(11.0), palette.text_muted);
    y += 30.0;

    // Hero banner.
    let hero_h = (rect.height() * 0.24).clamp(120.0, 200.0);
    let hero = Rect::from_min_size(Pos2::new(left, y), Vec2::new(content_w, hero_h));
    let radius = (palette.radius + 4.0) as u8;
    painter.rect_filled(hero, radius, mix(palette.card(), tint, 0.30));
    // Decorative arcs in the hero.
    painter.circle_stroke(Pos2::new(hero.right() - 70.0, hero.center().y), hero_h * 0.36, Stroke::new(2.0, with_alpha(tint, 130)));
    painter.circle_stroke(Pos2::new(hero.right() - 70.0, hero.center().y), hero_h * 0.24, Stroke::new(2.0, with_alpha(tint, 190)));
    painter.circle_filled(Pos2::new(hero.right() - 70.0, hero.center().y), hero_h * 0.10, tint);
    painter.text(
        Pos2::new(hero.left() + 24.0, hero.center().y - 10.0),
        Align2::LEFT_CENTER,
        "Rendu Servo, interface Burn.st",
        semibold(17.0),
        palette.text,
    );
    painter.text(
        Pos2::new(hero.left() + 24.0, hero.center().y + 14.0),
        Align2::LEFT_CENTER,
        "Le document réel s'affiche dans cette zone, sous la barre d'outils.",
        font(11.5),
        with_alpha(palette.text, 210),
    );
    y += hero_h + 22.0;

    // Body copy.
    let threshold = rect.bottom() - 120.0;
    let paragraphs = [
        "Burn.st dessine toute son interface avec burnst-ui : onglets, barre d'adresse, bouclier, sécurité, coffre, Tor, favoris, apparence, extensions et réglages partagent la même palette et le même moteur de rendu. Le moteur Servo s'occupe du document HTML, du CSS et du JavaScript.",
        "Dans l'application complète, cette page serait peinte par Servo puis composée sous la barre d'outils ; le panneau latéral réduit simplement la largeur allouée à la vue web. Le bouclier analyse les requêtes et retire les paramètres de suivi des adresses avant leur chargement.",
    ];
    for text in paragraphs {
        if y > threshold {
            break;
        }
        let galley = painter.layout(text.to_string(), font(13.0), palette.text, content_w);
        let h = galley.size().y;
        painter.galley(Pos2::new(left, y), galley, palette.text);
        y += h + 14.0;
    }

    // Feature cards.
    if y + 86.0 < rect.bottom() - 20.0 {
        let cards = [
            ("Bouclier intégré", "Listes EasyList, EasyPrivacy et hosts"),
            ("Sécurité locale", "Anti-hameçonnage, coffre, analyse des fichiers"),
            ("Personnalisation", "Thèmes, accent, widgets, densité, arrondis"),
        ];
        let gap = 10.0;
        let w = (content_w - gap * 2.0) / 3.0;
        for (i, (heading, sub)) in cards.into_iter().enumerate() {
            let r = Rect::from_min_size(Pos2::new(left + i as f32 * (w + gap), y), Vec2::new(w, 74.0));
            painter.rect_filled(r, 12u8, palette.card());
            painter.rect_stroke(r, 12u8, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
            painter.circle_filled(Pos2::new(r.left() + 18.0, r.top() + 22.0), 5.0, tint);
            painter.text(Pos2::new(r.left() + 30.0, r.top() + 22.0), Align2::LEFT_CENTER, heading, semibold(12.0), palette.text);
            let sub = truncate(&painter, sub, font(10.5), r.width() - 24.0, palette.text_muted);
            painter.text(Pos2::new(r.left() + 12.0, r.top() + 50.0), Align2::LEFT_CENTER, sub, font(10.5), palette.text_muted);
        }
    }
}

fn title_for(url: &str, host: &str) -> String {
    if host.ends_with("duckduckgo.com") {
        if let Some(q) = query_param(url, "q") {
            return format!("Recherche : {q}");
        }
    }
    match host {
        "github.com" => "GitHub".into(),
        "fr.wikipedia.org" | "wikipedia.org" | "en.wikipedia.org" => "Wikipédia".into(),
        "news.ycombinator.com" => "Hacker News".into(),
        "www.lemonde.fr" | "lemonde.fr" => "Le Monde".into(),
        "developer.mozilla.org" => "MDN Web Docs".into(),
        "servo.org" => "Servo — Moteur de rendu web".into(),
        "burnst.local" => "Burn.st".into(),
        "" => url.to_string(),
        other => other.trim_start_matches("www.").to_string(),
    }
}

fn query_param(url: &str, key: &str) -> Option<String> {
    let query = url.split_once('?')?.1.split('#').next().unwrap_or("");
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if k == key {
            return Some(percent_decode(v));
        }
    }
    None
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
                if let Some(v) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    out.push(v);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}


