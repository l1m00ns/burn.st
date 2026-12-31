//! The complete Burn.st settings document.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::search::{default_search_engines, SearchEngine};
use crate::theme::{parse_hex_color, Theme, ThemeName};

pub const SETTINGS_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub version: u32,
    pub general: GeneralSettings,
    pub appearance: AppearanceSettings,
    pub shield: ShieldSettings,
    pub privacy: PrivacySettings,
    pub security: SecuritySettings,
    pub tor: TorSettings,
    /// Action name -> shortcut, e.g. `"new_tab" -> "Ctrl+T"`.
    pub keybindings: BTreeMap<String, String>,
    pub search_engines: Vec<SearchEngine>,
    pub default_search_engine: String,
    pub site_exceptions: Vec<SiteException>,
    pub workspaces: Vec<Workspace>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            general: GeneralSettings::default(),
            appearance: AppearanceSettings::default(),
            shield: ShieldSettings::default(),
            privacy: PrivacySettings::default(),
            security: SecuritySettings::default(),
            tor: TorSettings::default(),
            keybindings: default_keybindings(),
            search_engines: default_search_engines(),
            default_search_engine: "duckduckgo".into(),
            site_exceptions: Vec::new(),
            workspaces: vec![Workspace::default()],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralSettings {
    /// `new_tab` or `restore`.
    pub startup: String,
    pub homepage: String,
    pub restore_session: bool,
    pub ask_where_to_save: bool,
    pub downloads_dir: String,
    pub language: String,
    /// Enable hardware acceleration for the engine.
    pub hardware_acceleration: bool,
    /// Unload inactive tabs from memory after a delay.
    pub memory_saver: MemorySaver,
    pub vertical_tabs: bool,
    pub show_bookmarks_bar: bool,
    pub show_status_bar: bool,
    pub warn_on_close_multiple_tabs: bool,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            startup: "new_tab".into(),
            homepage: "burnst://start".into(),
            restore_session: true,
            ask_where_to_save: true,
            downloads_dir: String::new(),
            language: "fr".into(),
            hardware_acceleration: true,
            memory_saver: MemorySaver::default(),
            vertical_tabs: false,
            show_bookmarks_bar: false,
            show_status_bar: true,
            warn_on_close_multiple_tabs: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MemorySaver {
    pub enabled: bool,
    /// Seconds of inactivity before a tab becomes a candidate for unloading.
    pub tab_sleep_after_seconds: u32,
    /// Never keep more than this many active (non-sleeping) tabs.
    pub max_active_tabs: u32,
}

impl Default for MemorySaver {
    fn default() -> Self {
        Self {
            enabled: true,
            tab_sleep_after_seconds: 900,
            max_active_tabs: 8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    pub theme: String,
    /// `#rrggbb` override for the theme accent colour.
    pub accent_color: String,
    pub corner_radius: u8,
    /// `compact`, `comfortable` or `cozy`.
    pub density: String,
    /// `floating`, `connected` or `minimal`.
    pub tab_style: String,
    /// `left` or `right`.
    pub sidebar_side: String,
    pub translucent: bool,
    pub background_blur: bool,
    pub animations: bool,
    pub reduce_motion: bool,
    pub font_family: String,
    pub font_size: f32,
    /// Page zoom applied to new tabs (1.0 = 100 %).
    pub page_zoom: f32,
    /// Extra CSS injected into `burnst://` chrome pages.
    pub custom_css: String,
    /// Start page wallpaper URL (empty = theme gradient).
    pub new_tab_wallpaper: String,
    pub new_tab_show_clock: bool,
    pub new_tab_show_shortcuts: bool,
    /// Widgets shown on the Burn.st start page, in display order.
    pub new_tab_widgets: Vec<WidgetConfig>,
    /// Free-form note kept in the start page notes widget.
    pub quick_note: String,
}

/// One toggleable start-page widget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetConfig {
    pub id: String,
    pub enabled: bool,
}

pub const WIDGET_IDS: [&str; 6] = ["clock", "quick_links", "shield", "bookmarks", "notes", "tor"];

pub fn widget_label(id: &str) -> &'static str {
    match id {
        "clock" => "Horloge",
        "quick_links" => "Liens rapides",
        "shield" => "Bouclier",
        "bookmarks" => "Favoris",
        "notes" => "Notes",
        "tor" => "Réseau Tor",
        _ => "Widget",
    }
}

pub fn default_new_tab_widgets() -> Vec<WidgetConfig> {
    WIDGET_IDS
        .iter()
        .map(|id| WidgetConfig {
            id: (*id).to_string(),
            enabled: *id != "tor",
        })
        .collect()
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme: "midnight".into(),
            accent_color: "#4fd1ff".into(),
            corner_radius: 14,
            density: "comfortable".into(),
            tab_style: "floating".into(),
            sidebar_side: "left".into(),
            translucent: true,
            background_blur: true,
            animations: true,
            reduce_motion: false,
            font_family: "Segoe UI Variable".into(),
            font_size: 14.0,
            page_zoom: 1.0,
            custom_css: String::new(),
            new_tab_wallpaper: String::new(),
            new_tab_show_clock: true,
            new_tab_show_shortcuts: true,
            new_tab_widgets: default_new_tab_widgets(),
            quick_note: String::new(),
        }
    }
}

impl AppearanceSettings {
    /// Resolve the selected built-in theme and apply user overrides.
    pub fn resolve_theme(&self) -> Theme {
        let base = ThemeName::parse(&self.theme).unwrap_or(ThemeName::Midnight);
        let mut theme = Theme::builtin(base);
        theme = theme.with_accent(&self.accent_color);
        theme.radius = self.corner_radius;
        // AMOLED keeps pure black surfaces: never translucent.
        theme.translucent = self.translucent && theme.dark && base != ThemeName::Amoled;
        if !self.font_family.trim().is_empty() {
            theme.font_family = self.font_family.clone();
        }
        if (10.0..=24.0).contains(&self.font_size) {
            theme.font_size = self.font_size;
        }
        theme
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProtectionLevel {
    Off,
    Standard,
    Strict,
}

impl ProtectionLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProtectionLevel::Off => "off",
            ProtectionLevel::Standard => "standard",
            ProtectionLevel::Strict => "strict",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilterListConfig {
    pub id: String,
    pub name: String,
    pub url: String,
    pub enabled: bool,
    /// `easylist` or `hosts`.
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShieldSettings {
    pub level: ProtectionLevel,
    pub cosmetic_filtering: bool,
    pub block_known_trackers: bool,
    /// Remove `utm_*`, `fbclid`, ... from URLs before loading them.
    pub strip_tracking_params: bool,
    pub upgrade_https: bool,
    /// `no-referrer`, `same-origin`, `strict-origin`, `strict-origin-when-cross-origin`.
    pub referrer_policy: String,
    pub lists: Vec<FilterListConfig>,
}

impl Default for ShieldSettings {
    fn default() -> Self {
        Self {
            level: ProtectionLevel::Standard,
            cosmetic_filtering: true,
            block_known_trackers: true,
            strip_tracking_params: true,
            upgrade_https: true,
            referrer_policy: "strict-origin-when-cross-origin".into(),
            lists: default_filter_lists(),
        }
    }
}

pub fn default_filter_lists() -> Vec<FilterListConfig> {
    vec![
        FilterListConfig {
            id: "easylist".into(),
            name: "EasyList".into(),
            url: "https://easylist.to/easylist/easylist.txt".into(),
            enabled: true,
            kind: "easylist".into(),
        },
        FilterListConfig {
            id: "easyprivacy".into(),
            name: "EasyPrivacy".into(),
            url: "https://easylist.to/easylist/easyprivacy.txt".into(),
            enabled: true,
            kind: "easylist".into(),
        },
        FilterListConfig {
            id: "liste-fr".into(),
            name: "Liste FR".into(),
            url: "https://easylist-downloads.adblockplus.org/liste_fr.txt".into(),
            enabled: true,
            kind: "easylist".into(),
        },
        FilterListConfig {
            id: "peter-lowe".into(),
            name: "Peter Lowe's Ad and tracking server list".into(),
            url: "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=hosts&showintro=0&mimetype=plaintext".into(),
            enabled: true,
            kind: "hosts".into(),
        },
    ]
}

/// Protections beyond the network filter: anti-phishing, download scanning,
/// anti-keylogger entry and automatic vault locking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SecuritySettings {
    /// Check navigations against the local anti-phishing heuristics.
    pub anti_phishing: bool,
    /// `warn` shows an interstitial with a way back; `block` refuses the URL.
    pub phishing_action: String,
    /// Run the heuristic analyser on every download.
    pub scan_downloads: bool,
    /// Also ask Microsoft Defender (when installed) before opening a file.
    pub defender_bridge: bool,
    /// Offer the shuffled on-screen keyboard for secrets.
    pub secure_keyboard: bool,
    /// Seconds before a copied password is cleared from the clipboard.
    pub clipboard_clear_seconds: u32,
    /// Lock the vault after this many minutes without input.
    pub idle_lock_minutes: u32,
}

impl Default for SecuritySettings {
    fn default() -> Self {
        Self {
            anti_phishing: true,
            phishing_action: "warn".into(),
            scan_downloads: true,
            defender_bridge: false,
            secure_keyboard: true,
            clipboard_clear_seconds: 20,
            idle_lock_minutes: 5,
        }
    }
}

/// Tor routing preferences. Burn.st itself speaks SOCKS5; the proxy has to be
/// provided by a Tor daemon (Tor Browser, Expert Bundle or system service).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TorSettings {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub control_port: u16,
    /// Empty means Tor's default cookie authentication (not usable without the cookie file).
    pub control_password: String,
    /// Start `tor_binary` when connecting and no daemon answers.
    pub launch_tor: bool,
    pub tor_binary: String,
    /// Ask for a fresh circuit (NEWNYM) on connect.
    pub new_circuit_on_start: bool,
}

impl Default for TorSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            host: "127.0.0.1".into(),
            port: 9050,
            control_port: 9051,
            control_password: String::new(),
            launch_tor: false,
            tor_binary: "tor".into(),
            new_circuit_on_start: false,
        }
    }
}

impl TorSettings {
    pub fn socks_url(&self) -> String {
        format!("socks5h://{}:{}", self.host, self.port)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrivacySettings {
    /// `block`, `partition` or `allow`.
    pub third_party_cookies: String,
    pub fingerprinting_protection: bool,
    pub do_not_track: bool,
    pub global_privacy_control: bool,
    pub https_only: bool,
    /// Items cleared when the browser exits: history, cookies, cache, downloads.
    pub clear_on_exit: Vec<String>,
    pub safe_browsing: bool,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            third_party_cookies: "partition".into(),
            fingerprinting_protection: true,
            do_not_track: true,
            global_privacy_control: true,
            https_only: true,
            clear_on_exit: vec!["cache".into()],
            safe_browsing: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SiteException {
    pub host: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shield_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cosmetic_filtering: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub javascript_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cookies: Option<String>,
}

impl SiteException {
    pub fn new(host: &str) -> Self {
        Self {
            host: host.trim().trim_end_matches('.').to_ascii_lowercase(),
            shield_enabled: None,
            cosmetic_filtering: None,
            javascript_enabled: None,
            cookies: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub color: String,
    pub icon: String,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            id: "default".into(),
            name: "Personnel".into(),
            color: "#4fd1ff".into(),
            icon: "home".into(),
        }
    }
}

pub fn default_keybindings() -> BTreeMap<String, String> {
    let pairs = [
        ("new_tab", "Ctrl+T"),
        ("close_tab", "Ctrl+W"),
        ("reopen_closed_tab", "Ctrl+Shift+T"),
        ("new_window", "Ctrl+N"),
        ("new_private_window", "Ctrl+Shift+N"),
        ("focus_address_bar", "Ctrl+L"),
        ("reload", "Ctrl+R"),
        ("hard_reload", "Ctrl+Shift+R"),
        ("back", "Alt+Left"),
        ("forward", "Alt+Right"),
        ("bookmark_page", "Ctrl+D"),
        ("show_bookmarks", "Ctrl+Shift+B"),
        ("toggle_shield_panel", "Ctrl+Shift+O"),
        ("open_extensions", "Ctrl+Shift+E"),
        ("open_settings", "Ctrl+Comma"),
        ("command_palette", "Ctrl+Shift+P"),
        ("next_tab", "Ctrl+Tab"),
        ("previous_tab", "Ctrl+Shift+Tab"),
        ("find_in_page", "Ctrl+F"),
        ("fullscreen", "F11"),
        ("print", "Ctrl+P"),
        ("screenshot", "Ctrl+Shift+S"),
        ("toggle_sidebar", "Ctrl+Shift+Y"),
        ("sleep_inactive_tabs", "Ctrl+Shift+H"),
    ];
    pairs.into_iter().map(|(a, k)| (a.to_string(), k.to_string())).collect()
}

/// Names of actions a keybinding may target.
pub const ACTIONS: &[&str] = &[
    "new_tab", "close_tab", "reopen_closed_tab", "new_window", "new_private_window",
    "focus_address_bar", "reload", "hard_reload", "back", "forward", "bookmark_page",
    "show_bookmarks", "toggle_shield_panel", "open_extensions", "open_settings",
    "command_palette", "next_tab", "previous_tab", "find_in_page", "fullscreen", "print",
    "screenshot", "toggle_sidebar", "sleep_inactive_tabs",
];

impl Settings {
    /// Load a settings file, falling back to defaults for missing fields.
    pub fn load(path: &Path) -> Result<Settings, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut settings: Settings = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        settings.normalize();
        Ok(settings)
    }

    /// Save atomically (write to `.tmp`, then rename).
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(())
    }

    /// Clamp out-of-range values back into supported ranges.
    pub fn normalize(&mut self) {
        self.version = SETTINGS_VERSION;
        let a = &mut self.appearance;
        a.corner_radius = a.corner_radius.min(28);
        a.font_size = a.font_size.clamp(10.0, 24.0);
        a.page_zoom = a.page_zoom.clamp(0.25, 5.0);
        if !["compact", "comfortable", "cozy"].contains(&a.density.as_str()) {
            a.density = "comfortable".into();
        }
        if !["floating", "connected", "minimal"].contains(&a.tab_style.as_str()) {
            a.tab_style = "floating".into();
        }
        if parse_hex_color(&a.accent_color).is_none() {
            a.accent_color = "#4fd1ff".into();
        }
        if !["left", "right"].contains(&a.sidebar_side.as_str()) {
            a.sidebar_side = "left".into();
        }
        // Keep only known widgets, preserve the user's order, append missing ones.
        let widgets = std::mem::take(&mut a.new_tab_widgets);
        let mut normalized: Vec<WidgetConfig> = Vec::with_capacity(WIDGET_IDS.len());
        for widget in widgets {
            if WIDGET_IDS.contains(&widget.id.as_str()) && !normalized.iter().any(|w| w.id == widget.id) {
                normalized.push(widget);
            }
        }
        for id in WIDGET_IDS {
            if !normalized.iter().any(|w| w.id == id) {
                normalized.push(WidgetConfig { id: id.to_string(), enabled: id != "tor" });
            }
        }
        a.new_tab_widgets = normalized;
        let s = &mut self.security;
        if !["warn", "block"].contains(&s.phishing_action.as_str()) {
            s.phishing_action = "warn".into();
        }
        s.clipboard_clear_seconds = s.clipboard_clear_seconds.clamp(5, 120);
        s.idle_lock_minutes = s.idle_lock_minutes.clamp(1, 240);
        let t = &mut self.tor;
        t.host = t.host.trim().to_string();
        if t.host.is_empty() {
            t.host = "127.0.0.1".into();
        }
        if t.port == 0 {
            t.port = 9050;
        }
        if t.control_port == 0 {
            t.control_port = 9051;
        }
        if t.tor_binary.trim().is_empty() {
            t.tor_binary = "tor".into();
        }
        let g = &mut self.general;
        if !["new_tab", "restore"].contains(&g.startup.as_str()) {
            g.startup = "new_tab".into();
        }
        // Keep at least one search engine and a valid default.
        if self.search_engines.is_empty() {
            self.search_engines = default_search_engines();
        }
        if !self.search_engines.iter().any(|e| e.id == self.default_search_engine) {
            self.default_search_engine = self.search_engines[0].id.clone();
        }
        // Drop keybindings that target unknown actions and restore defaults for
        // known actions missing from a partial/corrupted file.
        self.keybindings.retain(|action, _| ACTIONS.contains(&action.as_str()));
        for (action, shortcut) in default_keybindings() {
            self.keybindings.entry(action).or_insert(shortcut);
        }
    }

    /// Human-readable validation warnings; an empty list means the settings are clean.
    pub fn validate(&self) -> Vec<String> {
        let mut warnings = Vec::new();
        if ThemeName::parse(&self.appearance.theme).is_none() {
            warnings.push(format!("thème inconnu : {}", self.appearance.theme));
        }
        if parse_hex_color(&self.appearance.accent_color).is_none() {
            warnings.push(format!("couleur d'accent invalide : {}", self.appearance.accent_color));
        }
        if !(10.0..=24.0).contains(&self.appearance.font_size) {
            warnings.push("taille de police hors limites (10–24)".into());
        }
        if !(0.25..=5.0).contains(&self.appearance.page_zoom) {
            warnings.push("zoom hors limites (25 %–500 %)".into());
        }
        if !self.search_engines.iter().any(|e| e.id == self.default_search_engine) {
            warnings.push("moteur de recherche par défaut introuvable".into());
        }
        for engine in &self.search_engines {
            if !engine.url_template.contains("{query}") {
                warnings.push(format!("le moteur '{}' n'a pas de placeholder {{query}}", engine.name));
            }
        }
        for (action, _shortcut) in &self.keybindings {
            if !ACTIONS.contains(&action.as_str()) {
                warnings.push(format!("action inconnue dans les raccourcis : {action}"));
            }
            // An empty shortcut is valid: it means "action non liée".
        }
        for list in &self.shield.lists {
            if !["easylist", "hosts"].contains(&list.kind.as_str()) {
                warnings.push(format!("type de liste inconnu pour '{}': {}", list.name, list.kind));
            }
        }
        if !(5..=120).contains(&self.security.clipboard_clear_seconds) {
            warnings.push("effacement du presse-papiers hors limites (5–120 s)".into());
        }
        if !(1..=240).contains(&self.security.idle_lock_minutes) {
            warnings.push("verrouillage automatique hors limites (1–240 min)".into());
        }
        if !["warn", "block"].contains(&self.security.phishing_action.as_str()) {
            warnings.push("action anti-hameçonnage inconnue".into());
        }
        if self.tor.port == 0 {
            warnings.push("port SOCKS Tor invalide".into());
        }
        warnings
    }

    /// The effective shield state for a host, taking site exceptions into account.
    pub fn shield_enabled_for(&self, host: &str) -> bool {
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        let exception = self
            .site_exceptions
            .iter()
            .filter(|e| host == e.host || host.ends_with(&format!(".{}", e.host)))
            .max_by_key(|e| e.host.len());
        match exception.and_then(|e| e.shield_enabled) {
            Some(enabled) => enabled && self.shield.level != ProtectionLevel::Off,
            None => self.shield.level != ProtectionLevel::Off,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_are_valid() {
        let s = Settings::default();
        assert!(s.validate().is_empty(), "{:?}", s.validate());
        assert_eq!(s.default_search_engine, "duckduckgo");
        assert!(s.shield_enabled_for("example.com"));
    }

    #[test]
    fn json_roundtrip() {
        let mut s = Settings::default();
        s.appearance.theme = "paper".into();
        s.appearance.accent_color = "#ff5500".into();
        s.site_exceptions.push(SiteException {
            shield_enabled: Some(false),
            ..SiteException::new("example.com")
        });
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(s, back);
        assert!(!back.shield_enabled_for("www.example.com"));
        assert!(back.shield_enabled_for("other.org"));
    }

    #[test]
    fn partial_json_uses_defaults_and_normalizes() {
        let json = r#"{ "appearance": { "theme": "nord", "font_size": 999.0, "accent_color": "nope" }, "general": { "startup": "weird" }, "keybindings": { "bogus": "Ctrl+Q" } }"#;
        let mut s: Settings = serde_json::from_str(json).unwrap();
        s.normalize();
        assert_eq!(s.appearance.theme, "nord");
        assert_eq!(s.appearance.font_size, 24.0);
        assert_eq!(s.appearance.accent_color, "#4fd1ff");
        assert_eq!(s.general.startup, "new_tab");
        assert!(!s.keybindings.contains_key("bogus"));
        assert!(s.keybindings.contains_key("new_tab"));
    }

    #[test]
    fn theme_resolution() {
        let mut a = AppearanceSettings::default();
        a.theme = "amoled".into();
        a.accent_color = "#ff0000".into();
        a.corner_radius = 4;
        a.translucent = true;
        let t = a.resolve_theme();
        assert_eq!(t.name, "amoled");
        assert_eq!(t.accent, "#ff0000");
        assert_eq!(t.accent_text, "#ffffff");
        assert_eq!(t.radius, 4);
        assert!(!t.translucent, "amoled is never translucent");
    }

    #[test]
    fn validation_flags_problems() {
        let mut s = Settings::default();
        s.appearance.theme = "does-not-exist".into();
        s.search_engines.push(SearchEngine {
            id: "broken".into(),
            name: "Broken".into(),
            keyword: "x".into(),
            url_template: "https://example.com/".into(),
            suggest_url: None,
        });
        let w = s.validate();
        assert!(w.iter().any(|m| m.contains("thème inconnu")));
        assert!(w.iter().any(|m| m.contains("Broken")));
    }
}
