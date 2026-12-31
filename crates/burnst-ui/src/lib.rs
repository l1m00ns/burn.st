//! Burn.st interface.
//!
//! `burnst-ui` draws the entire Burn.st browser chrome with egui: the unified
//! custom titlebar and tab strip, the shield badge, the omnibox navigation bar,
//! floating viewport framing, and the eight side panels. It is shared by the
//! standalone preview application and by the Burn.st port of Servoshell.

pub mod chrome;
pub mod color;
pub mod features;
pub mod icons;
pub mod panels;
pub mod widgets;
#[cfg(feature = "preview")]
pub mod preview;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Instant;

use burnst_core::{BookmarkStore, Settings, Theme};
use burnst_ext::ConversionReport;
use burnst_shield::{Request, ResourceType, Shield, ShieldStats, Verdict, DEFAULT_BLOCKLIST};

pub use burnst_guard::{analyze_url, PhishReport, RiskLevel};
pub use chrome::{draw_viewport_frame, show_chrome, ChromeAction, ChromeOutput, TabInfo, VIEWPORT_INSET};
pub use features::{BookmarkPanel, SecurityPanel, TorPanel, VaultPanel};

/// Decision of the local anti-phishing guard for a navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhishVerdict {
    Allow,
    Warn,
    Block,
}

impl BurnstUi {
    /// Classify `url` according to the anti-phishing settings. Returns the
    /// report alongside the verdict so the embedder can display the reasons.
    pub fn phishing_check(&self, url: &str) -> (PhishVerdict, Option<PhishReport>) {
        let security = &self.settings.security;
        if !security.anti_phishing {
            return (PhishVerdict::Allow, None);
        }
        let report = analyze_url(url);
        if !report.is_risky() {
            return (PhishVerdict::Allow, None);
        }
        let verdict = if security.phishing_action == "block" {
            PhishVerdict::Block
        } else {
            PhishVerdict::Warn
        };
        (verdict, Some(report))
    }
}

/// Which side panel is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Shield,
    Security,
    Vault,
    Tor,
    Bookmarks,
    Appearance,
    Extensions,
    Settings,
}

impl Panel {
    /// Display order in the compact icon rail: protections first.
    pub const ALL: [Panel; 8] = [
        Panel::Shield,
        Panel::Security,
        Panel::Vault,
        Panel::Tor,
        Panel::Bookmarks,
        Panel::Appearance,
        Panel::Extensions,
        Panel::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Panel::Shield => "Bouclier",
            Panel::Security => "Sécurité",
            Panel::Vault => "Coffre",
            Panel::Tor => "Tor",
            Panel::Bookmarks => "Favoris",
            Panel::Appearance => "Apparence",
            Panel::Extensions => "Extensions",
            Panel::Settings => "Réglages",
        }
    }

    pub fn icon(self) -> icons::Icon {
        match self {
            Panel::Shield => icons::Icon::ShieldCheck,
            Panel::Security => icons::Icon::Security,
            Panel::Vault => icons::Icon::Vault,
            Panel::Tor => icons::Icon::Tor,
            Panel::Bookmarks => icons::Icon::Bookmarks,
            Panel::Appearance => icons::Icon::Appearance,
            Panel::Extensions => icons::Icon::Extensions,
            Panel::Settings => icons::Icon::Settings,
        }
    }
}

/// Outcome of a quick shield test launched from the side panel.
#[derive(Debug, Clone)]
pub struct ShieldTestResult {
    pub url: String,
    pub blocked: bool,
    pub exception: bool,
    pub rule: String,
}

struct ShieldLoadResult {
    shield: Shield,
    sources: Vec<String>,
    errors: Vec<String>,
}

/// Zero-allocation snapshot of every setting affecting the visual theme.
#[derive(Debug, Clone, PartialEq)]
struct AppearanceKey {
    theme: String,
    accent_color: String,
    corner_radius: u8,
    font_size_bits: u32,
    font_family: String,
    translucent: bool,
}

impl AppearanceKey {
    fn matches(&self, settings: &Settings) -> bool {
        let a = &settings.appearance;
        self.corner_radius == a.corner_radius
            && self.font_size_bits == a.font_size.to_bits()
            && self.translucent == a.translucent
            && self.theme == a.theme
            && self.accent_color == a.accent_color
            && self.font_family == a.font_family
    }

    fn from_settings(settings: &Settings) -> Self {
        let a = &settings.appearance;
        Self {
            theme: a.theme.clone(),
            accent_color: a.accent_color.clone(),
            corner_radius: a.corner_radius,
            font_size_bits: a.font_size.to_bits(),
            font_family: a.font_family.clone(),
            translucent: a.translucent,
        }
    }
}

/// All mutable UI state of a Burn.st window.
pub struct BurnstUi {
    pub settings: Settings,
    pub settings_path: PathBuf,
    pub theme: Theme,
    pub address_text: String,
    /// True while the user is editing the address bar.
    pub address_dirty: bool,
    pub panel: Option<Panel>,
    /// True when the embedder uses a frameless window and Burn.st draws the titlebar.
    pub custom_titlebar: bool,
    /// True when the host window is maximized (adjusts border radius & restore icon).
    pub window_maximized: bool,
    pub shield: Shield,
    pub shield_loading: bool,
    shield_rx: Option<Receiver<ShieldLoadResult>>,
    pub shield_sources: Vec<String>,
    pub shield_errors: Vec<String>,
    pub shield_test_url: String,
    pub shield_test_result: Option<ShieldTestResult>,
    pub extensions: Vec<ConversionReport>,
    pub extension_dir: PathBuf,
    pub ext_source: String,
    pub ext_dest: String,
    pub ext_message: Option<Result<String, String>>,
    pub bookmarks: BookmarkStore,
    pub bookmarks_path: PathBuf,
    pub bookmark_panel: BookmarkPanel,
    pub vault: VaultPanel,
    pub security: SecurityPanel,
    pub tor: TorPanel,
    /// Navigation requested by a panel (bookmark, vault entry, widget).
    pub pending_navigation: Option<String>,
    /// Debounced settings save (never stalls slider drags or typing).
    settings_dirty_at: Option<Instant>,
    /// Cached snapshot used to detect panel edits only after real user input.
    last_saved_settings: Settings,
    pub preview: bool,
    /// Transient pill toast shown at bottom of viewport.
    pub status: Option<(String, Instant)>,
    last_theme_key: AppearanceKey,
}

impl Drop for BurnstUi {
    fn drop(&mut self) {
        if self.settings_dirty_at.take().is_some() {
            let _ = self.settings.save(&self.settings_path);
        }
    }
}

impl BurnstUi {
    /// Create the UI state. Loads `settings_path` when it exists and starts a
    /// background load of the enabled filter lists found on disk.
    pub fn new(mut settings: Settings, settings_path: PathBuf) -> Self {
        settings.normalize();
        let theme = settings.appearance.resolve_theme();
        let last_theme_key = AppearanceKey::from_settings(&settings);
        let last_saved_settings = settings.clone();
        let config_dir = settings_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let extension_dir = config_dir.join("extensions");
        let bookmarks_path = config_dir.join("bookmarks.json");
        let bookmarks = BookmarkStore::load_or_default(&bookmarks_path);
        let vault = VaultPanel::new(config_dir.join("vault.bvs"));
        let security = SecurityPanel::new(config_dir.join("quarantine"));
        let tor = TorPanel::new(config_dir.clone(), &settings.tor);
        let bookmark_panel = BookmarkPanel::default();
        let mut ui = Self {
            settings,
            settings_path,
            theme,
            address_text: String::new(),
            address_dirty: false,
            panel: None,
            custom_titlebar: false,
            window_maximized: false,
            shield: Shield::new(),
            shield_loading: false,
            shield_rx: None,
            shield_sources: vec!["Liste intégrée".into()],
            shield_errors: Vec::new(),
            shield_test_url: String::new(),
            shield_test_result: None,
            extensions: Vec::new(),
            extension_dir,
            ext_source: String::new(),
            ext_dest: String::new(),
            ext_message: None,
            bookmarks,
            bookmarks_path,
            bookmark_panel,
            vault,
            security,
            tor,
            pending_navigation: None,
            settings_dirty_at: None,
            last_saved_settings,
            preview: false,
            status: None,
            last_theme_key,
        };
        ui.load_builtin_shield();
        ui.start_filter_load();
        ui.refresh_extensions();
        ui
    }

    /// Load settings from `path` if present, otherwise defaults.
    pub fn with_settings_file(path: PathBuf) -> Self {
        let settings = if path.is_file() {
            Settings::load(&path).unwrap_or_default()
        } else {
            Settings::default()
        };
        Self::new(settings, path)
    }

    fn load_builtin_shield(&mut self) {
        let mut shield = Shield::new();
        shield.add_filter_list(DEFAULT_BLOCKLIST);
        self.shield = shield;
    }

    fn start_filter_load(&mut self) {
        let Some(dir) = find_filterlists_dir(&self.settings_path) else {
            return;
        };
        let mut files: Vec<(String, PathBuf, bool)> = Vec::new();
        for list in self.settings.shield.lists.iter().filter(|l| l.enabled) {
            if let Some(file) = filter_file_for_list(&list.id, &dir) {
                files.push((list.name.clone(), file, list.kind == "hosts"));
            }
        }
        if files.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.shield_loading = true;
        self.shield_rx = Some(rx);
        std::thread::spawn(move || {
            let mut shield = Shield::new();
            shield.add_filter_list(DEFAULT_BLOCKLIST);
            let mut sources = Vec::new();
            let mut errors = Vec::new();
            for (name, path, hosts) in files {
                match std::fs::read_to_string(&path) {
                    Ok(text) => {
                        if hosts {
                            shield.add_hosts(&text);
                        } else {
                            shield.add_filter_list(&text);
                        }
                        sources.push(name);
                    }
                    Err(err) => errors.push(format!("{name} : {err}")),
                }
            }
            let _ = tx.send(ShieldLoadResult { shield, sources, errors });
        });
    }

    /// Non-blocking poll of background workers (filter lists, Tor, Defender,
    /// clipboard clearing, idle locking, debounced settings saves). Returns
    /// true when visible state changed and the window should repaint.
    pub fn poll_background(&mut self, ctx: &egui::Context) -> bool {
        let mut changed = false;
        if self.shield_rx.is_some() {
            match self.shield_rx.as_ref().map(|rx| rx.try_recv()) {
                Some(Ok(result)) => {
                    self.shield = result.shield;
                    self.shield_sources = result.sources;
                    self.shield_errors = result.errors;
                    self.shield_loading = false;
                    self.shield_rx = None;
                    changed = true;
                }
                Some(Err(TryRecvError::Disconnected)) => {
                    self.shield_loading = false;
                    self.shield_rx = None;
                    changed = true;
                }
                _ => {}
            }
        }
        if let Some((_, at)) = &self.status {
            if at.elapsed() >= std::time::Duration::from_secs(3) {
                self.status = None;
                changed = true;
            }
        }
        changed |= self.poll_feature_workers(ctx);
        changed
    }

    /// True while a background task or timed security action needs the UI loop
    /// to wake up even without user input.
    pub fn needs_background_tick(&self) -> bool {
        self.shield_loading
            || self.vault.clipboard_pending()
            || self.tor.busy()
            || self.security.defender_busy()
            || self.settings_dirty_at.is_some()
            || self.status.is_some()
    }

    /// Suggested repaint wait for background tasks (fast while loading filters).
    pub fn background_tick_interval(&self) -> std::time::Duration {
        if self.shield_loading {
            std::time::Duration::from_millis(45)
        } else {
            std::time::Duration::from_millis(200)
        }
    }

    /// Save bookmarks now; errors are reported through the status toast.
    pub fn save_bookmarks(&mut self) -> bool {
        match self.bookmarks.save(&self.bookmarks_path) {
            Ok(()) => true,
            Err(err) => {
                self.status = Some((format!("Favoris non enregistrés : {err}"), Instant::now()));
                false
            }
        }
    }

    /// Add or remove `url` from the bookmarks, persist, and return whether it
    /// is bookmarked afterwards. Empty URLs are ignored.
    pub fn toggle_bookmark(&mut self, title: &str, url: &str) -> bool {
        if url.trim().is_empty() {
            return false;
        }
        let now = self.bookmarks.toggle(title, url);
        if self.save_bookmarks() {
            self.status = Some((
                if now { "Ajouté aux favoris".into() } else { "Retiré des favoris".into() },
                Instant::now(),
            ));
        }
        now
    }

    /// Check whether settings changed relative to last snapshot and schedule a debounced save.
    pub(crate) fn sync_settings_dirty(&mut self) {
        if self.settings != self.last_saved_settings {
            self.last_saved_settings = self.settings.clone();
            self.settings_dirty_at = Some(Instant::now());
        }
    }

    /// Ask for a settings save on the next background tick (debounced 320 ms).
    pub fn queue_settings_save(&mut self) {
        self.settings_dirty_at = Some(Instant::now());
    }

    /// Flush a queued settings save if the debounce delay elapsed.
    fn flush_queued_settings(&mut self) {
        let Some(since) = self.settings_dirty_at else {
            return;
        };
        if since.elapsed() >= std::time::Duration::from_millis(320) {
            self.settings_dirty_at = None;
            self.save_settings();
        }
    }

    pub fn shield_stats(&self) -> &ShieldStats {
        self.shield.stats()
    }

    /// Number shown in the shield badge.
    pub fn shield_rule_count(&self) -> usize {
        let stats = self.shield.stats();
        stats.network_rules + stats.exception_rules
    }

    /// True when the shield is enabled (not set to Off).
    pub fn shield_active(&self) -> bool {
        !matches!(self.settings.shield.level, burnst_core::ProtectionLevel::Off)
    }

    /// Update the navigation URL shown in the address bar unless the user is typing.
    pub fn note_url_changed(&mut self, url: &str) {
        if !self.address_dirty {
            self.address_text = url.to_string();
        }
    }

    pub fn toggle_panel(&mut self, panel: Panel) {
        self.panel = if self.panel == Some(panel) { None } else { Some(panel) };
    }

    /// Resolve and apply the theme derived from the current settings (zero allocations when unchanged).
    pub fn refresh_theme(&mut self, ctx: &egui::Context) -> bool {
        if self.last_theme_key.matches(&self.settings) {
            return false;
        }
        self.last_theme_key = AppearanceKey::from_settings(&self.settings);
        self.theme = self.settings.appearance.resolve_theme();
        apply_egui_theme(ctx, &self.theme);
        true
    }

    /// Save settings to disk immediately.
    pub fn save_settings(&mut self) {
        self.last_saved_settings = self.settings.clone();
        if let Err(err) = self.settings.save(&self.settings_path) {
            self.status = Some((format!("Erreur d'enregistrement : {err}"), Instant::now()));
        }
    }

    pub fn run_shield_test(&mut self) {
        let url = self.shield_test_url.trim().to_string();
        if url.is_empty() {
            self.shield_test_result = None;
            return;
        }
        let verdict = self.shield.check(&Request::new(&url, "", ResourceType::Document));
        self.shield_test_result = Some(match verdict {
            Verdict::Block { rule } => ShieldTestResult { url, blocked: true, exception: false, rule },
            Verdict::Allow { exception } => ShieldTestResult { url, blocked: false, exception: true, rule: exception },
            Verdict::NoMatch => ShieldTestResult { url, blocked: false, exception: false, rule: String::new() },
        });
    }

    /// Scan the extension directory for converted packages.
    pub fn refresh_extensions(&mut self) {
        self.extensions.clear();
        let Ok(entries) = std::fs::read_dir(&self.extension_dir) else {
            return;
        };
        for entry in entries.flatten() {
            let report = entry.path().join(burnst_ext::REPORT_FILE_NAME);
            if let Ok(text) = std::fs::read_to_string(report) {
                if let Ok(parsed) = serde_json::from_str::<ConversionReport>(&text) {
                    self.extensions.push(parsed);
                }
            }
        }
        self.extensions.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    }

    /// Convert `source` into `extension_dir/<slug>`. Returns true on success.
    pub fn convert_extension(&mut self, source: &Path) -> bool {
        let slug = slug_from_name(
            &std::fs::read_to_string(source.join("manifest.json"))
                .ok()
                .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
                .and_then(|v| v.get("name").and_then(|n| n.as_str()).map(str::to_string))
                .unwrap_or_else(|| "extension".into()),
        );
        let dest = self.extension_dir.join(slug);
        match burnst_ext::convert_extension(source, &dest) {
            Ok(report) => {
                self.ext_message = Some(Ok(format!(
                    "{} converti — {:.0} % de compatibilité",
                    report.name,
                    report.completeness * 100.0
                )));
                self.refresh_extensions();
                true
            }
            Err(err) => {
                self.ext_message = Some(Err(err.to_string()));
                false
            }
        }
    }

    /// Directory of the bundled example extension, when running from a checkout.
    pub fn example_extension_dir() -> Option<PathBuf> {
        let mut candidates = vec![
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/chrome-mv3-news-tidy"),
            PathBuf::from("examples/chrome-mv3-news-tidy"),
        ];
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("examples/chrome-mv3-news-tidy"));
            }
        }
        candidates.into_iter().find(|p| p.join("manifest.json").is_file())
    }
}

fn slug_from_name(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = true;
    for ch in name.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() { "extension".into() } else { slug }
}

/// Locate the directory holding filter list files.
pub fn find_filterlists_dir(settings_path: &Path) -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("BURNST_FILTER_DIR") {
        let path = PathBuf::from(dir);
        if path.is_dir() {
            return Some(path);
        }
    }
    if let Some(parent) = settings_path.parent() {
        let path = parent.join("filterlists");
        if path.is_dir() {
            return Some(path);
        }
    }
    let cwd = PathBuf::from("data").join("filterlists");
    if cwd.is_dir() {
        return Some(cwd);
    }
    let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/filterlists");
    if bundled.is_dir() {
        return Some(bundled);
    }
    None
}

fn filter_file_for_list(id: &str, dir: &Path) -> Option<PathBuf> {
    let name = match id {
        "easylist" => "easylist.txt",
        "easyprivacy" => "easyprivacy.txt",
        "liste-fr" => "liste_fr.txt",
        "peter-lowe" => "peter-lowe-hosts.txt",
        other => {
            let candidate = dir.join(format!("{other}.txt"));
            return candidate.is_file().then_some(candidate);
        }
    };
    let path = dir.join(name);
    path.is_file().then_some(path)
}

/// Human-readable French label for a theme identifier.
pub fn theme_display_name(theme: &str) -> &'static str {
    match burnst_core::ThemeName::parse(theme) {
        Some(burnst_core::ThemeName::Midnight) => "Midnight",
        Some(burnst_core::ThemeName::Amoled) => "AMOLED",
        Some(burnst_core::ThemeName::Paper) => "Paper",
        Some(burnst_core::ThemeName::Nord) => "Nord",
        Some(burnst_core::ThemeName::Moss) => "Moss",
        None => "Midnight",
    }
}

/// Compact human count: 118239 -> "118 k", 3572 -> "3,6 k" (French style).
pub fn compact_count(n: usize) -> String {
    if n < 1000 {
        format!("{n}")
    } else if n < 1_000_000 {
        let k = n as f64 / 1000.0;
        if k >= 100.0 {
            format!("{:.0} k", k)
        } else {
            format!("{:.1} k", k).replace('.', ",")
        }
    } else {
        format!("{:.1} M", n as f64 / 1_000_000.0).replace('.', ",")
    }
}

/// Push the Burn.st palette into egui's own style (used by text edits, tooltips, scrollbars).
pub fn apply_egui_theme(ctx: &egui::Context, theme: &Theme) {
    use egui::{Stroke, Theme as EguiTheme, ThemePreference, Visuals};
    let palette = color::Palette::from_theme(theme);
    let preference = if palette.dark { ThemePreference::Dark } else { ThemePreference::Light };
    ctx.set_theme(preference);
    let mut visuals = if palette.dark { Visuals::dark() } else { Visuals::light() };
    visuals.panel_fill = palette.chrome_bg();
    visuals.window_fill = palette.surface;
    visuals.extreme_bg_color = palette.well();
    visuals.faint_bg_color = palette.card();
    visuals.override_text_color = Some(palette.text);
    visuals.selection.bg_fill = palette.accent_soft();
    visuals.selection.stroke = Stroke::new(1.0, palette.accent);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.separator());
    visuals.window_corner_radius = palette.ctrl_radius(14.0).into();
    visuals.menu_corner_radius = palette.ctrl_radius(12.0).into();
    visuals.popup_shadow = egui::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: color::with_alpha(egui::Color32::BLACK, if palette.dark { 130 } else { 42 }),
    };
    ctx.set_visuals_of(if palette.dark { EguiTheme::Dark } else { EguiTheme::Light }, visuals);
}

/// Default settings file path (`%APPDATA%/burnst/settings.json` on Windows).
pub fn default_settings_path() -> PathBuf {
    let base = std::env::var_os("BURNST_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("burnst").join("settings.json")
}
