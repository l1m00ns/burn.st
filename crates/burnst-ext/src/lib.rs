//! Burn.st extension converter.
//!
//! Converts Chrome (MV2/MV3) and Firefox WebExtension packages into a
//! Burn.st extension package:
//!
//! * `burnst-manifest.json` — normalised, version-independent manifest
//! * `burnst-ext-shim.js`  — runtime shim exposing both `chrome.*` (callbacks
//!   and promises) and `browser.*` (promises) on top of the native bridge
//! * `shield/<id>.json`    — declarativeNetRequest rule sets handed to the
//!   Burn.st shield
//! * `burnst-conversion-report.{json,md}` — what was translated, what is only
//!   partially supported, and what cannot work at all.
//!
//! The converter is deliberately honest: anything it cannot faithfully
//! translate is listed in the report rather than silently dropped.

pub mod permissions;

use std::fmt;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use permissions::{is_host_permission, translate, Support};

pub const SHIM_FILE_NAME: &str = "burnst-ext-shim.js";
pub const MANIFEST_FILE_NAME: &str = "burnst-manifest.json";
pub const REPORT_FILE_NAME: &str = "burnst-conversion-report.json";
pub const REPORT_MD_FILE_NAME: &str = "burnst-conversion-report.md";
pub const SHIM_JS: &str = include_str!("../shim/burnst-ext-shim.js");

#[derive(Debug)]
pub enum ExtError {
    Io { path: String, message: String },
    Manifest(String),
}

impl fmt::Display for ExtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExtError::Io { path, message } => write!(f, "E/S ({path}) : {message}"),
            ExtError::Manifest(m) => write!(f, "manifeste : {m}"),
        }
    }
}

impl std::error::Error for ExtError {}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceInfo {
    pub browser: String,
    pub manifest_version: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackgroundSpec {
    /// `service-worker`, `scripts` or `page`.
    pub kind: String,
    pub scripts: Vec<String>,
    pub module: bool,
    pub persistent: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContentScript {
    pub matches: Vec<String>,
    pub exclude_matches: Vec<String>,
    pub js: Vec<String>,
    pub css: Vec<String>,
    pub run_at: String,
    pub all_frames: bool,
    pub match_about_blank: bool,
    pub world: String,
}

impl Default for ContentScript {
    fn default() -> Self {
        Self {
            matches: Vec::new(),
            exclude_matches: Vec::new(),
            js: Vec::new(),
            css: Vec::new(),
            run_at: "document_idle".into(),
            all_frames: false,
            match_about_blank: false,
            world: "ISOLATED".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionSpec {
    /// Original key: `action`, `browser_action` or `page_action`.
    pub key: String,
    pub default_title: String,
    pub default_popup: String,
    pub default_icon: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionsSpec {
    pub page: String,
    pub open_in_tab: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WarEntry {
    pub resources: Vec<String>,
    pub matches: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DnrRuleSet {
    pub id: String,
    /// Path as declared in the source manifest.
    pub path: String,
    pub enabled: bool,
    /// Destination relative to the converted package root.
    pub shield_file: String,
}

/// Normalised Burn.st manifest (written as `burnst-manifest.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BurnstManifest {
    pub burnst_manifest_version: u32,
    pub id: String,
    pub name: String,
    pub short_name: Option<String>,
    pub version: String,
    pub description: String,
    pub author: Option<String>,
    pub homepage_url: Option<String>,
    pub icons: Value,
    pub source: SourceInfo,
    pub capabilities: Vec<String>,
    pub optional_capabilities: Vec<String>,
    pub partial_capabilities: Vec<String>,
    pub unsupported_permissions: Vec<String>,
    pub host_permissions: Vec<String>,
    pub background: Option<BackgroundSpec>,
    pub content_scripts: Vec<ContentScript>,
    pub action: Option<ActionSpec>,
    pub options: Option<OptionsSpec>,
    pub web_accessible_resources: Vec<WarEntry>,
    pub content_security_policy: Option<String>,
    pub declarative_net_request_rules: Vec<DnrRuleSet>,
    pub incognito: String,
    pub minimum_chrome_version: Option<String>,
    /// Runtime shim that must be loaded before any extension script.
    pub shim: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConversionReport {
    pub generator: String,
    pub source_path: String,
    pub destination_path: String,
    pub name: String,
    pub version: String,
    pub source_browser: String,
    pub source_manifest_version: u32,
    pub files_copied: usize,
    pub bytes_copied: u64,
    pub capabilities: Vec<String>,
    pub partial_capabilities: Vec<String>,
    pub unsupported_permissions: Vec<String>,
    pub unconverted_keys: Vec<String>,
    pub dropped_manifest_keys: Vec<String>,
    pub warnings: Vec<String>,
    pub shield_rule_files: Vec<String>,
    /// 0.0–1.0 estimate of how much of the declared permission surface is honoured.
    pub completeness: f32,
    /// True when nothing was unsupported, partial, unconverted or dropped.
    pub fully_supported: bool,
}

/// Keys that are fully understood by the converter (either translated or
/// deliberately carried over).
const HANDLED_KEYS: &[&str] = &[
    "manifest_version", "name", "short_name", "version", "description", "author", "homepage_url", "icons",
    "permissions", "optional_permissions", "host_permissions", "background", "content_scripts", "action",
    "browser_action", "page_action", "options_ui", "options_page", "web_accessible_resources",
    "content_security_policy", "declarative_net_request", "incognito", "browser_specific_settings",
    "applications", "default_locale", "version_name", "minimum_chrome_version", "key", "update_url",
];

/// Keys that are known but have no Burn.st runtime equivalent yet.
const UNCONVERTED_KEYS: &[(&str, &str)] = &[
    ("commands", "raccourcis clavier de l'extension non convertis"),
    ("omnibox", "mots-clés omnibox non convertis"),
    ("chrome_url_overrides", "pages de remplacement (nouvel onglet, historique) non converties"),
    ("devtools_page", "page DevTools non convertie"),
    ("side_panel", "panneau latéral non converti"),
    ("sidebar_action", "panneau latéral Firefox non converti"),
    ("sandbox", "pages sandbox non converties"),
    ("tts_engine", "moteur de synthèse vocale non converti"),
    ("externally_connectable", "connexions externes non converties"),
    ("oauth2", "flux OAuth non converti"),
    ("user_scripts", "scripts utilisateur non convertis"),
    ("storage", "schéma de stockage managé non converti"),
    ("protocol_handlers", "gestionnaires de protocoles non convertis"),
    ("theme", "thème d'extension non appliqué à l'interface Burn.st"),
    ("dictionaries", "dictionnaires non convertis"),
    ("intents", "intents non convertis"),
];

/// Normalise a parsed `manifest.json` into a [`BurnstManifest`].
pub fn normalize_manifest(manifest: &Value) -> Result<BurnstManifest, ExtError> {
    let obj = manifest
        .as_object()
        .ok_or_else(|| ExtError::Manifest("manifest.json doit être un objet JSON".into()))?;

    let mut warnings: Vec<String> = Vec::new();
    let mv = obj.get("manifest_version").and_then(Value::as_u64).unwrap_or(2) as u32;
    if mv != 2 && mv != 3 {
        return Err(ExtError::Manifest(format!(
            "manifest_version {mv} non pris en charge (2 ou 3 attendus)"
        )));
    }
    if !obj.contains_key("manifest_version") {
        warnings.push("manifest_version absent : version 2 supposée".into());
    }

    let raw_name = obj.get("name").and_then(Value::as_str).unwrap_or("").trim().to_string();
    if raw_name.is_empty() {
        warnings.push("manifest sans 'name' : nom de repli utilisé".into());
    }
    if raw_name.contains("__MSG_") {
        warnings.push("nom localisé (__MSG_...) : résolu à l'exécution via _locales".into());
    }
    let name = if raw_name.is_empty() { "Extension sans nom".to_string() } else { raw_name };
    let version = obj.get("version").and_then(Value::as_str).unwrap_or("0.0.0").trim().to_string();

    // ------------------------------------------------------------- browser
    let browser = detect_browser(obj, mv);
    let source = SourceInfo { browser: browser.clone(), manifest_version: mv };

    // --------------------------------------------------------- permissions
    let mut capabilities: Vec<String> = Vec::new();
    let mut optional_capabilities: Vec<String> = Vec::new();
    let mut partial_capabilities: Vec<String> = Vec::new();
    let mut unsupported_permissions: Vec<String> = Vec::new();
    let mut host_permissions: Vec<String> = string_array(obj.get("host_permissions"));

    let add_permission = |perm: &str,
                              optional: bool,
                              capabilities: &mut Vec<String>,
                              optional_capabilities: &mut Vec<String>,
                              partial_capabilities: &mut Vec<String>,
                              unsupported_permissions: &mut Vec<String>,
                              host_permissions: &mut Vec<String>,
                              warnings: &mut Vec<String>| {
        if is_host_permission(perm) {
            host_permissions.push(perm.to_string());
            return;
        }
        match translate(perm) {
            Some(info) => match info.support {
                Support::Full => {
                    let target = if optional { optional_capabilities } else { capabilities };
                    if !target.iter().any(|c| c == info.capability) {
                        target.push(info.capability.to_string());
                    }
                }
                Support::Partial => {
                    if optional {
                        if !optional_capabilities.iter().any(|c| c == info.capability) {
                            optional_capabilities.push(info.capability.to_string());
                        }
                    } else if !capabilities.iter().any(|c| c == info.capability) {
                        capabilities.push(info.capability.to_string());
                    }
                    if !partial_capabilities.iter().any(|c| c == info.capability) {
                        partial_capabilities.push(info.capability.to_string());
                    }
                }
                Support::None => {
                    if optional {
                        warnings.push(format!("permission optionnelle non prise en charge : {perm}"));
                    } else {
                        unsupported_permissions.push(perm.to_string());
                        warnings.push(format!("permission non prise en charge : {perm}"));
                    }
                }
            },
            None => {
                if optional {
                    warnings.push(format!("permission optionnelle inconnue : {perm}"));
                } else {
                    unsupported_permissions.push(perm.to_string());
                    warnings.push(format!("permission inconnue : {perm}"));
                }
            }
        }
    };

    for perm in string_array(obj.get("permissions")) {
        add_permission(
            &perm,
            false,
            &mut capabilities,
            &mut optional_capabilities,
            &mut partial_capabilities,
            &mut unsupported_permissions,
            &mut host_permissions,
            &mut warnings,
        );
    }
    for perm in string_array(obj.get("optional_permissions")) {
        add_permission(
            &perm,
            true,
            &mut capabilities,
            &mut optional_capabilities,
            &mut partial_capabilities,
            &mut unsupported_permissions,
            &mut host_permissions,
            &mut warnings,
        );
    }
    dedup(&mut host_permissions);
    dedup(&mut unsupported_permissions);
    dedup(&mut partial_capabilities);

    // ---------------------------------------------------------- background
    let mut background = None;
    match obj.get("background") {
        Some(Value::Object(bg)) => {
            let module = bg.get("type").and_then(Value::as_str) == Some("module");
            if let Some(sw) = bg.get("service_worker").and_then(Value::as_str) {
                background = Some(BackgroundSpec {
                    kind: "service-worker".into(),
                    scripts: vec![sw.to_string()],
                    module,
                    persistent: false,
                });
            } else if let Some(scripts_value) = bg.get("scripts") {
                let scripts = string_array(Some(scripts_value));
                if scripts.is_empty() {
                    warnings.push("background.scripts est vide : arrière-plan ignoré".into());
                } else {
                    let default_persistent = mv == 2 && browser != "firefox";
                    let persistent = bg.get("persistent").and_then(Value::as_bool).unwrap_or(default_persistent);
                    background = Some(BackgroundSpec { kind: "scripts".into(), scripts, module, persistent });
                }
            } else if let Some(page) = bg.get("page").and_then(Value::as_str) {
                background = Some(BackgroundSpec {
                    kind: "page".into(),
                    scripts: vec![page.to_string()],
                    module,
                    persistent: true,
                });
                warnings.push("background.page : chargé comme script d'arrière-plan".into());
            } else {
                warnings.push("background sans scripts ni service_worker : ignoré".into());
            }
        }
        Some(Value::Null) | None => {}
        Some(_) => warnings.push("background a un type inattendu : ignoré".into()),
    }

    // ------------------------------------------------------ content scripts
    let mut content_scripts = Vec::new();
    match obj.get("content_scripts") {
        Some(Value::Array(items)) => {
            for (index, item) in items.iter().enumerate() {
                let Some(entry) = item.as_object() else {
                    warnings.push(format!("content_scripts[{index}] n'est pas un objet : ignoré"));
                    continue;
                };
                let mut matches = Vec::new();
                for pattern in string_array(entry.get("matches")) {
                    if is_valid_match_pattern(&pattern) {
                        matches.push(pattern);
                    } else {
                        warnings.push(format!("content_scripts[{index}] : motif invalide ignoré : {pattern}"));
                    }
                }
                if matches.is_empty() {
                    warnings.push(format!("content_scripts[{index}] sans motif valide : ignoré"));
                    continue;
                }
                let js = string_array(entry.get("js"));
                let css = string_array(entry.get("css"));
                if js.is_empty() && css.is_empty() {
                    warnings.push(format!("content_scripts[{index}] sans fichier js/css : ignoré"));
                    continue;
                }
                let mut exclude_matches = Vec::new();
                for pattern in string_array(entry.get("exclude_matches")) {
                    if is_valid_match_pattern(&pattern) {
                        exclude_matches.push(pattern);
                    } else {
                        warnings.push(format!("content_scripts[{index}] : exclude_matches invalide ignoré : {pattern}"));
                    }
                }
                let run_at = entry
                    .get("run_at")
                    .and_then(Value::as_str)
                    .filter(|s| matches!(*s, "document_start" | "document_end" | "document_idle"))
                    .unwrap_or("document_idle")
                    .to_string();
                let world = entry.get("world").and_then(Value::as_str).unwrap_or("ISOLATED").to_string();
                if world != "ISOLATED" {
                    warnings.push(format!(
                        "content_scripts[{index}] : monde '{world}' non isolé, exécuté dans le monde isolé Burn.st"
                    ));
                }
                content_scripts.push(ContentScript {
                    matches,
                    exclude_matches,
                    js,
                    css,
                    run_at,
                    all_frames: entry.get("all_frames").and_then(Value::as_bool).unwrap_or(false),
                    match_about_blank: entry.get("match_about_blank").and_then(Value::as_bool).unwrap_or(false),
                    world: "ISOLATED".into(),
                });
            }
        }
        Some(Value::Null) | None => {}
        Some(_) => warnings.push("content_scripts a un type inattendu : ignoré".into()),
    }

    // --------------------------------------------------------------- action
    let mut action = None;
    let action_keys: Vec<&str> = ["action", "browser_action", "page_action"]
        .into_iter()
        .filter(|k| obj.get(*k).map_or(false, |v| v.is_object()))
        .collect();
    if action_keys.len() > 1 {
        warnings.push(format!("plusieurs clés d'action déclarées ({}) : '{}' retenue", action_keys.join(", "), action_keys[0]));
    }
    if let Some(key) = action_keys.first() {
        if let Some(a) = obj.get(*key).and_then(Value::as_object) {
            action = Some(ActionSpec {
                key: (*key).to_string(),
                default_title: a.get("default_title").and_then(Value::as_str).unwrap_or("").to_string(),
                default_popup: a.get("default_popup").and_then(Value::as_str).unwrap_or("").to_string(),
                default_icon: a.get("default_icon").cloned().unwrap_or(Value::Null),
            });
        }
    }

    // -------------------------------------------------------------- options
    let options = match obj.get("options_ui") {
        Some(Value::Object(o)) => o.get("page").and_then(Value::as_str).map(|page| OptionsSpec {
            page: page.to_string(),
            open_in_tab: o.get("open_in_tab").and_then(Value::as_bool).unwrap_or(true),
        }),
        _ => obj.get("options_page").and_then(Value::as_str).map(|page| OptionsSpec {
            page: page.to_string(),
            open_in_tab: true,
        }),
    };

    // -------------------------------------------- web accessible resources
    let mut web_accessible_resources: Vec<WarEntry> = Vec::new();
    if let Some(Value::Array(items)) = obj.get("web_accessible_resources") {
        let mut strings: Vec<String> = Vec::new();
        for item in items {
            match item {
                Value::String(s) => strings.push(s.clone()),
                Value::Object(o) => {
                    let resources = string_array(o.get("resources"));
                    let matches = string_array(o.get("matches"));
                    if o.contains_key("extension_ids") {
                        warnings.push("web_accessible_resources.extension_ids ignoré (accès limité aux pages web)".into());
                    }
                    if !resources.is_empty() {
                        web_accessible_resources.push(WarEntry { resources, matches });
                    }
                }
                _ => {}
            }
        }
        if !strings.is_empty() {
            web_accessible_resources.push(WarEntry { resources: strings, matches: vec!["<all_urls>".into()] });
        }
    }

    // ------------------------------------------------------------------ CSP
    let content_security_policy = match obj.get("content_security_policy") {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Object(o)) => {
            if o.len() > 1 {
                warnings.push("content_security_policy : seule 'extension_pages' est conservée".into());
            }
            o.get("extension_pages").and_then(Value::as_str).map(str::to_string)
        }
        _ => None,
    };

    // -------------------------------------------- declarativeNetRequest
    let mut declarative_net_request_rules: Vec<DnrRuleSet> = Vec::new();
    if let Some(dnr) = obj.get("declarative_net_request").and_then(Value::as_object) {
        for (index, rule) in dnr.get("rule_resources").and_then(Value::as_array).into_iter().flatten().enumerate() {
            let id = rule.get("id").and_then(Value::as_str).unwrap_or("").trim();
            let path = rule.get("path").and_then(Value::as_str).unwrap_or("").trim();
            if id.is_empty() || path.is_empty() {
                warnings.push(format!("declarative_net_request.rule_resources[{index}] sans id/path : ignoré"));
                continue;
            }
            declarative_net_request_rules.push(DnrRuleSet {
                id: id.to_string(),
                path: path.to_string(),
                enabled: rule.get("enabled").and_then(Value::as_bool).unwrap_or(true),
                shield_file: format!("shield/{}.json", slug(id)),
            });
        }
    }

    // --------------------------------------------------- key accounting
    let mut unconverted_keys = Vec::new();
    let mut dropped_manifest_keys = Vec::new();
    for key in obj.keys() {
        if HANDLED_KEYS.contains(&key.as_str()) {
            continue;
        }
        if let Some((_, message)) = UNCONVERTED_KEYS.iter().find(|(k, _)| k == key) {
            unconverted_keys.push(key.clone());
            warnings.push(format!("clé '{key}' non convertie : {message}"));
        } else {
            dropped_manifest_keys.push(key.clone());
            warnings.push(format!("clé inconnue ignorée : {key}"));
        }
    }
    dropped_manifest_keys.sort();
    unconverted_keys.sort();

    let id = slug(&format!("{name}-{version}"));
    Ok(BurnstManifest {
        burnst_manifest_version: 1,
        id,
        name,
        short_name: obj.get("short_name").and_then(Value::as_str).map(str::to_string),
        version,
        description: obj.get("description").and_then(Value::as_str).unwrap_or("").to_string(),
        author: obj.get("author").and_then(Value::as_str).map(str::to_string),
        homepage_url: obj.get("homepage_url").and_then(Value::as_str).map(str::to_string),
        icons: obj.get("icons").cloned().unwrap_or(Value::Null),
        source,
        capabilities,
        optional_capabilities,
        partial_capabilities,
        unsupported_permissions,
        host_permissions,
        background,
        content_scripts,
        action,
        options,
        web_accessible_resources,
        content_security_policy,
        declarative_net_request_rules,
        incognito: obj.get("incognito").and_then(Value::as_str).unwrap_or("spanning").to_string(),
        minimum_chrome_version: obj.get("minimum_chrome_version").and_then(Value::as_str).map(str::to_string),
        shim: SHIM_FILE_NAME.to_string(),
        warnings,
    })
}

fn detect_browser(obj: &serde_json::Map<String, Value>, mv: u32) -> String {
    if obj.contains_key("browser_specific_settings") || obj.contains_key("applications") {
        return "firefox".into();
    }
    let bg = obj.get("background").and_then(Value::as_object);
    if bg.map_or(false, |b| b.contains_key("service_worker")) || mv == 3 {
        return "chrome".into();
    }
    if obj.contains_key("browser_action") || obj.contains_key("page_action") || bg.is_some() {
        // MV2 with background scripts is ambiguous (Chrome and Firefox share it).
        return "chrome".into();
    }
    "generic".into()
}

/// Convert an unpacked extension directory into a Burn.st extension package.
pub fn convert_extension(src: &Path, dest: &Path) -> Result<ConversionReport, ExtError> {
    let manifest_path = src.join("manifest.json");
    let manifest_text = fs::read_to_string(&manifest_path).map_err(|e| ExtError::Io {
        path: manifest_path.display().to_string(),
        message: e.to_string(),
    })?;
    let manifest_value: Value = serde_json::from_str(&manifest_text)
        .map_err(|e| ExtError::Manifest(format!("manifest.json invalide : {e}")))?;
    let mut burnst = normalize_manifest(&manifest_value)?;

    fs::create_dir_all(dest).map_err(|e| ExtError::Io {
        path: dest.display().to_string(),
        message: e.to_string(),
    })?;
    let src_abs = fs::canonicalize(src).map_err(|e| ExtError::Io {
        path: src.display().to_string(),
        message: e.to_string(),
    })?;
    let dest_abs = fs::canonicalize(dest).map_err(|e| ExtError::Io {
        path: dest.display().to_string(),
        message: e.to_string(),
    })?;
    if dest_abs == src_abs || dest_abs.starts_with(&src_abs) {
        return Err(ExtError::Manifest(
            "le dossier de destination doit être différent du dossier source et ne pas se trouver dedans".into(),
        ));
    }

    let mut report = ConversionReport {
        generator: format!("burnst-ext {}", env!("CARGO_PKG_VERSION")),
        source_path: src_abs.display().to_string(),
        destination_path: dest_abs.display().to_string(),
        name: burnst.name.clone(),
        version: burnst.version.clone(),
        source_browser: burnst.source.browser.clone(),
        source_manifest_version: burnst.source.manifest_version,
        files_copied: 0,
        bytes_copied: 0,
        capabilities: burnst.capabilities.clone(),
        partial_capabilities: burnst.partial_capabilities.clone(),
        unsupported_permissions: burnst.unsupported_permissions.clone(),
        unconverted_keys: Vec::new(),
        dropped_manifest_keys: Vec::new(),
        warnings: Vec::new(),
        shield_rule_files: Vec::new(),
        completeness: 1.0,
        fully_supported: true,
    };

    copy_dir(src, dest, &mut report)?;

    // Copy declarativeNetRequest rule sets into the package's shield folder.
    for rule_set in &burnst.declarative_net_request_rules {
        let from = src.join(&rule_set.path);
        match fs::read_to_string(&from) {
            Ok(text) => {
                if serde_json::from_str::<Value>(&text).is_err() {
                    report
                        .warnings
                        .push(format!("ruleset '{}' n'est pas un JSON valide (copié tel quel)", rule_set.id));
                }
                let to = dest.join(&rule_set.shield_file);
                if let Some(parent) = to.parent() {
                    fs::create_dir_all(parent).map_err(|e| ExtError::Io {
                        path: parent.display().to_string(),
                        message: e.to_string(),
                    })?;
                }
                fs::write(&to, text).map_err(|e| ExtError::Io {
                    path: to.display().to_string(),
                    message: e.to_string(),
                })?;
                report.shield_rule_files.push(rule_set.shield_file.clone());
            }
            Err(e) => report.warnings.push(format!(
                "ruleset '{}' introuvable ('{}'), ignoré : {e}",
                rule_set.id, rule_set.path
            )),
        }
    }
    dedup(&mut report.shield_rule_files);

    // Generated files.
    let shim_path = dest.join(SHIM_FILE_NAME);
    fs::write(&shim_path, SHIM_JS).map_err(|e| ExtError::Io {
        path: shim_path.display().to_string(),
        message: e.to_string(),
    })?;

    // Merge manifest warnings and compute the report summary.
    let mut warnings = burnst.warnings.clone();
    warnings.extend(report.warnings.iter().cloned());
    burnst.warnings = warnings.clone();
    report.warnings = warnings;

    let (unconverted, dropped) = key_accounting(&manifest_value);
    report.unconverted_keys = unconverted;
    report.dropped_manifest_keys = dropped;

    let (completeness, fully) = score(&burnst);
    report.completeness = completeness;
    report.fully_supported = fully;

    let manifest_out = dest.join(MANIFEST_FILE_NAME);
    fs::write(&manifest_out, serde_json::to_string_pretty(&burnst).map_err(|e| ExtError::Manifest(e.to_string()))?)
        .map_err(|e| ExtError::Io {
            path: manifest_out.display().to_string(),
            message: e.to_string(),
        })?;

    let report_out = dest.join(REPORT_FILE_NAME);
    fs::write(&report_out, serde_json::to_string_pretty(&report).map_err(|e| ExtError::Manifest(e.to_string()))?)
        .map_err(|e| ExtError::Io {
            path: report_out.display().to_string(),
            message: e.to_string(),
        })?;

    let report_md = dest.join(REPORT_MD_FILE_NAME);
    fs::write(&report_md, render_report_markdown(&report, &burnst)).map_err(|e| ExtError::Io {
        path: report_md.display().to_string(),
        message: e.to_string(),
    })?;

    Ok(report)
}

fn key_accounting(manifest: &Value) -> (Vec<String>, Vec<String>) {
    let mut unconverted = Vec::new();
    let mut dropped = Vec::new();
    if let Some(obj) = manifest.as_object() {
        for key in obj.keys() {
            if HANDLED_KEYS.contains(&key.as_str()) {
                continue;
            }
            if UNCONVERTED_KEYS.iter().any(|(k, _)| k == key) {
                unconverted.push(key.clone());
            } else {
                dropped.push(key.clone());
            }
        }
    }
    dropped.sort();
    unconverted.sort();
    (unconverted, dropped)
}

fn score(manifest: &BurnstManifest) -> (f32, bool) {
    let full = manifest
        .capabilities
        .iter()
        .filter(|c| !manifest.partial_capabilities.contains(c))
        .count() as f32;
    let partial = manifest.partial_capabilities.len() as f32;
    let unsupported = manifest.unsupported_permissions.len() as f32;
    let total = full + partial + unsupported;
    let completeness = if total == 0.0 { 1.0 } else { (full + 0.5 * partial) / total };
    let fully_supported = manifest.unsupported_permissions.is_empty()
        && manifest.partial_capabilities.is_empty()
        && manifest.partial_capabilities.is_empty()
        && !manifest.warnings.iter().any(|w| w.contains("non convertie") || w.contains("non converti"));
    ((completeness * 100.0).round() / 100.0, fully_supported)
}

fn copy_dir(src: &Path, dest: &Path, report: &mut ConversionReport) -> Result<(), ExtError> {
    fs::create_dir_all(dest).map_err(|e| ExtError::Io {
        path: dest.display().to_string(),
        message: e.to_string(),
    })?;
    let entries = fs::read_dir(src).map_err(|e| ExtError::Io {
        path: src.display().to_string(),
        message: e.to_string(),
    })?;
    for entry in entries {
        let entry = entry.map_err(|e| ExtError::Io {
            path: src.display().to_string(),
            message: e.to_string(),
        })?;
        let from = entry.path();
        let to = dest.join(entry.file_name());
        let file_type = entry.file_type().map_err(|e| ExtError::Io {
            path: from.display().to_string(),
            message: e.to_string(),
        })?;
        if file_type.is_dir() {
            copy_dir(&from, &to, report)?;
        } else if file_type.is_file() {
            // Never carry stale generated artefacts from an earlier conversion.
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if matches!(
                name.as_ref(),
                MANIFEST_FILE_NAME | REPORT_FILE_NAME | REPORT_MD_FILE_NAME | SHIM_FILE_NAME
            ) {
                continue;
            }
            let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
            fs::copy(&from, &to).map_err(|e| ExtError::Io {
                path: from.display().to_string(),
                message: e.to_string(),
            })?;
            report.files_copied += 1;
            report.bytes_copied += len;
        } else {
            report.warnings.push(format!("entrée ignorée (type non géré) : {}", from.display()));
        }
    }
    Ok(())
}

fn render_report_markdown(report: &ConversionReport, manifest: &BurnstManifest) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Rapport de conversion Burn.st — {} {}\n\n", report.name, report.version));
    out.push_str(&format!("- **Source** : `{}` ({}, manifest v{})\n", report.source_path, report.source_browser, report.source_manifest_version));
    out.push_str(&format!("- **Destination** : `{}`\n", report.destination_path));
    out.push_str(&format!("- **Fichiers copiés** : {} ({:.1} Kio)\n", report.files_copied, report.bytes_copied as f64 / 1024.0));
    out.push_str(&format!("- **Compatibilité estimée** : {:.0} %\n", report.completeness * 100.0));
    out.push_str(&format!("- **Prise en charge complète** : {}\n\n", if report.fully_supported { "oui" } else { "non" }));

    out.push_str("## Capacités\n\n");
    if report.capabilities.is_empty() {
        out.push_str("_aucune permission d'API déclarée_\n");
    }
    for cap in &report.capabilities {
        if report.partial_capabilities.contains(cap) {
            out.push_str(&format!("- ⚠️ `{cap}` — partielle\n"));
        } else {
            out.push_str(&format!("- ✅ `{cap}`\n"));
        }
    }
    if !manifest.host_permissions.is_empty() {
        out.push_str(&format!("\nAccès aux sites : {}\n", manifest.host_permissions.iter().map(|p| format!("`{p}`")).collect::<Vec<_>>().join(", ")));
    }

    out.push_str("\n## Permissions non prises en charge\n\n");
    if report.unsupported_permissions.is_empty() {
        out.push_str("_aucune_\n");
    } else {
        for p in &report.unsupported_permissions {
            out.push_str(&format!("- ❌ `{p}` — ignorée par le runtime\n"));
        }
    }

    if !report.unconverted_keys.is_empty() || !report.dropped_manifest_keys.is_empty() {
        out.push_str("\n## Clés de manifeste non converties\n\n");
        for k in &report.unconverted_keys {
            out.push_str(&format!("- `{k}` (connue, sans équivalent Burn.st)\n"));
        }
        for k in &report.dropped_manifest_keys {
            out.push_str(&format!("- `{k}` (inconnue, ignorée)\n"));
        }
    }

    out.push_str("\n## Arrière-plan, contenu, action\n\n");
    match &manifest.background {
        Some(bg) => out.push_str(&format!("- Arrière-plan : `{}` ({}{})\n", bg.scripts.join("`, `"), bg.kind, if bg.module { ", module" } else { "" })),
        None => out.push_str("- Arrière-plan : aucun\n"),
    }
    out.push_str(&format!("- Scripts de contenu : {}\n", manifest.content_scripts.len()));
    out.push_str(&format!(
        "- Action : {}\n",
        manifest.action.as_ref().map(|a| format!("`{}` (popup: `{}`)", a.key, a.default_popup)).unwrap_or_else(|| "aucune".into())
    ));
    if !report.shield_rule_files.is_empty() {
        out.push_str(&format!("- Rulesets de blocage : {}\n", report.shield_rule_files.join(", ")));
    }

    out.push_str("\n## Avertissements\n\n");
    if report.warnings.is_empty() {
        out.push_str("_aucun_\n");
    } else {
        for w in &report.warnings {
            out.push_str(&format!("- {w}\n"));
        }
    }

    out.push_str("\n## Fichiers générés\n\n");
    out.push_str(&format!("- `{MANIFEST_FILE_NAME}` — manifeste normalisé Burn.st\n"));
    out.push_str(&format!("- `{SHIM_FILE_NAME}` — shim d'exécution `chrome.*` / `browser.*`\n"));
    out.push_str(&format!("- `{REPORT_FILE_NAME}` / `{REPORT_MD_FILE_NAME}` — ce rapport\n"));
    out
}

fn string_array(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

fn dedup(values: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    values.retain(|v| seen.insert(v.clone()));
}

/// Lowercase ASCII slug: `"My Extension"` -> `"my-extension"`.
pub fn slug(input: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "extension".into()
    } else {
        trimmed
    }
}

/// Validate a Chrome/Firefox match pattern closely enough to reject garbage.
pub fn is_valid_match_pattern(pattern: &str) -> bool {
    if pattern == "<all_urls>" {
        return true;
    }
    let Some((scheme, rest)) = pattern.split_once("://") else {
        return false;
    };
    if !matches!(scheme, "*" | "http" | "https" | "file" | "ftp") {
        return false;
    }
    let Some(slash) = rest.find('/') else {
        return false;
    };
    let host = &rest[..slash];
    if scheme == "file" {
        return host.is_empty() || host == "*";
    }
    if host.is_empty() {
        return false;
    }
    if host == "*" {
        return true;
    }
    if let Some(domain) = host.strip_prefix("*.") {
        return is_domain(domain);
    }
    is_domain(host)
}

fn is_domain(d: &str) -> bool {
    !d.is_empty()
        && !d.contains(['*', ':', '/', ' '])
        && d.split('.')
            .all(|label| !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn slug_and_patterns() {
        assert_eq!(slug("My Cool Extension!"), "my-cool-extension");
        assert_eq!(slug("???"), "extension");
        assert!(is_valid_match_pattern("<all_urls>"));
        assert!(is_valid_match_pattern("*://*.example.com/*"));
        assert!(is_valid_match_pattern("https://example.com/path/*"));
        assert!(is_valid_match_pattern("file:///*"));
        assert!(!is_valid_match_pattern("example.com"));
        assert!(!is_valid_match_pattern("https://example.com"));
        assert!(!is_valid_match_pattern("javascript://*/*"));
        assert!(!is_valid_match_pattern("*://*bad*/*"));
    }

    #[test]
    fn normalize_chrome_mv2() {
        let manifest = json!({
            "manifest_version": 2,
            "name": "Ad Hoc Blocker",
            "version": "1.2.3",
            "description": "test",
            "permissions": ["storage", "tabs", "webRequest", "webRequestBlocking", "*://*.example.com/*", "https://news.test/*", "unknownThing"],
            "optional_permissions": ["history", "proxy"],
            "background": { "scripts": ["bg.js"], "persistent": false },
            "content_scripts": [{
                "matches": ["*://*.example.com/*", "not a pattern"],
                "js": ["content.js"],
                "css": ["content.css"],
                "run_at": "document_end",
                "all_frames": true
            }],
            "browser_action": { "default_title": "Block", "default_popup": "popup.html" },
            "options_page": "options.html",
            "web_accessible_resources": ["img/logo.png"],
            "commands": { "toggle": { "suggested_key": { "default": "Alt+B" } } }
        });
        let m = normalize_manifest(&manifest).unwrap();
        assert_eq!(m.id, "ad-hoc-blocker-1-2-3");
        assert_eq!(m.source.browser, "chrome");
        assert_eq!(m.source.manifest_version, 2);
        assert_eq!(m.capabilities, vec!["storage", "tabs", "webRequest"]);
        assert_eq!(m.partial_capabilities, vec!["webRequest"]);
        assert_eq!(m.unsupported_permissions, vec!["webRequestBlocking", "unknownThing"]);
        assert_eq!(m.host_permissions, vec!["*://*.example.com/*", "https://news.test/*"]);
        assert_eq!(m.optional_capabilities, vec!["history"]);
        let bg = m.background.as_ref().unwrap();
        assert_eq!(bg.kind, "scripts");
        assert_eq!(bg.scripts, vec!["bg.js"]);
        assert!(!bg.persistent);
        assert_eq!(m.content_scripts.len(), 1);
        assert_eq!(m.content_scripts[0].matches, vec!["*://*.example.com/*"]);
        assert_eq!(m.content_scripts[0].run_at, "document_end");
        assert!(m.content_scripts[0].all_frames);
        assert_eq!(m.action.as_ref().unwrap().key, "browser_action");
        assert_eq!(m.options.as_ref().unwrap().page, "options.html");
        assert_eq!(m.web_accessible_resources[0].matches, vec!["<all_urls>"]);
        assert!(m.warnings.iter().any(|w| w.contains("non convertie") && w.contains("commands")));
        assert!(m.warnings.iter().any(|w| w.contains("permission optionnelle")));
    }

    #[test]
    fn normalize_firefox_mv3() {
        let manifest = json!({
            "manifest_version": 3,
            "name": "Fox Tool",
            "version": "0.1",
            "browser_specific_settings": { "gecko": { "id": "fox@example.org" } },
            "permissions": ["storage", "menus", "scripting"],
            "host_permissions": ["<all_urls>"],
            "background": { "scripts": ["background.js"] },
            "action": { "default_popup": "popup.html" },
            "web_accessible_resources": [{ "resources": ["img/*"], "matches": ["https://example.org/*"] }],
            "declarative_net_request": { "rule_resources": [{ "id": "ads", "enabled": true, "path": "rules/ads.json" }] }
        });
        let m = normalize_manifest(&manifest).unwrap();
        assert_eq!(m.source.browser, "firefox");
        assert_eq!(m.source.manifest_version, 3);
        assert_eq!(m.capabilities, vec!["storage", "menus", "scripting"]);
        assert_eq!(m.background.as_ref().unwrap().kind, "scripts");
        assert_eq!(m.declarative_net_request_rules.len(), 1);
        assert_eq!(m.declarative_net_request_rules[0].shield_file, "shield/ads.json");
        assert_eq!(m.web_accessible_resources[0].matches, vec!["https://example.org/*"]);
        assert!(m.unsupported_permissions.is_empty());
    }

    #[test]
    fn rejects_bad_manifests() {
        assert!(normalize_manifest(&json!([])).is_err());
        assert!(normalize_manifest(&json!({ "manifest_version": 4 })).is_err());
    }

    #[test]
    fn end_to_end_conversion() {
        let root = std::env::temp_dir().join(format!("burnst-ext-test-{}", std::process::id()));
        let src = root.join("src");
        let dest = root.join("out");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(src.join("rules")).unwrap();
        fs::write(
            src.join("manifest.json"),
            serde_json::to_string_pretty(&json!({
                "manifest_version": 3,
                "name": "E2E Ext",
                "version": "2.0.0",
                "permissions": ["storage", "declarativeNetRequest", "webRequestBlocking"],
                "host_permissions": ["<all_urls>"],
                "background": { "service_worker": "sw.js", "type": "module" },
                "action": { "default_popup": "popup.html" },
                "content_scripts": [{ "matches": ["<all_urls>"], "js": ["cs.js"] }],
                "declarative_net_request": { "rule_resources": [{ "id": "main-rules", "enabled": true, "path": "rules/main.json" }] }
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(src.join("sw.js"), "console.log('sw');").unwrap();
        fs::write(src.join("popup.html"), "<h1>hi</h1>").unwrap();
        fs::write(src.join("cs.js"), "console.log('cs');").unwrap();
        fs::write(src.join("rules/main.json"), r#"[{"id":1,"priority":1,"action":{"type":"block"},"condition":{"urlFilter":"||ads.test^"}}]"#).unwrap();

        let report = convert_extension(&src, &dest).unwrap();
        assert_eq!(report.name, "E2E Ext");
        assert_eq!(report.files_copied, 5);
        assert!(dest.join(SHIM_FILE_NAME).exists());
        assert!(dest.join(MANIFEST_FILE_NAME).exists());
        assert!(dest.join(REPORT_FILE_NAME).exists());
        assert!(dest.join(REPORT_MD_FILE_NAME).exists());
        assert!(dest.join("shield/main-rules.json").exists());
        assert_eq!(report.shield_rule_files, vec!["shield/main-rules.json"]);
        assert_eq!(report.unsupported_permissions, vec!["webRequestBlocking"]);
        let completeness = report.completeness;
        assert!((0.5..0.9).contains(&completeness), "{completeness}");
        assert!(!report.fully_supported);

        let m: BurnstManifest = serde_json::from_str(&fs::read_to_string(dest.join(MANIFEST_FILE_NAME)).unwrap()).unwrap();
        assert_eq!(m.burnst_manifest_version, 1);
        assert!(m.background.as_ref().unwrap().module);
        assert_eq!(m.background.as_ref().unwrap().kind, "service-worker");
        assert_eq!(m.capabilities, vec!["storage", "shield"]);
        assert_eq!(m.host_permissions, vec!["<all_urls>"]);
        assert!(m.warnings.iter().any(|w| w.contains("webRequestBlocking")));

        // Converting into a subdirectory of the source must fail.
        let nested = src.join("out");
        assert!(convert_extension(&src, &nested).is_err());
        let _ = fs::remove_dir_all(&root);
    }
}
