/**
 * Declared-capability analysis for Chrome MV2/MV3 and Firefox manifests.
 *
 * Mirrors the permission classes documented in `docs/EXTENSIONS.md` and the
 * `burnst-ext` crate. This is a preview of the conversion report shown in the
 * browser console — the actual package conversion (files, shim, DNR rules)
 * runs in the Rust CLI: `burnst ext convert <source> <destination>`.
 */

export const FULL_PERMISSIONS = new Set([
  "activeTab", "alarms", "bookmarks", "browsingData", "clipboardRead", "clipboardWrite", "contextMenus",
  "menus", "cookies", "declarativeNetRequest", "declarativeNetRequestWithHostAccess",
  "declarativeNetRequestFeedback", "downloads", "history", "idle", "notifications", "privacy", "scripting",
  "search", "sessions", "storage", "tabs", "topSites", "webNavigation", "theme", "unlimitedStorage",
]);

export const PARTIAL_PERMISSIONS = new Set([
  "contentSettings", "fontSettings", "geolocation", "management", "offscreen", "pageCapture", "power",
  "printing", "sidePanel", "sidebarAction", "tabCapture", "tabGroups", "tts", "webRequest", "find",
  "browserSettings", "networkStatus", "userScripts", "dns", "devtools", "declarativeNetRequestFeedback",
]);

export const UNSUPPORTED_PERMISSIONS = new Set([
  "webRequestBlocking", "webRequestFilterResponse", "webRequestAuthProvider", "proxy", "debugger",
  "nativeMessaging", "identity", "identity.email", "gcm", "printerProvider", "certificateProvider",
  "desktopCapture", "vpnProvider", "wallpaper", "platformKeys", "webAuthenticationProxy", "readingList",
  "processes", "ttsEngine", "loginState", "contextualIdentities", "pkcs11", "captivePortal", "activityLog",
  "normandyAddonStudy", "trials", "geckoProfiler", "mozillaAddons", "telemetry", "urlbar", "system.cpu",
  "system.memory", "system.storage", "enterprise.networkingAttributes", "enterprise.platformKeys",
  "chromeosInfoPrivate", "fileSystem", "fileSystemProvider", "fileBrowserPrivate",
]);

/** Manifest keys recognized by the converter but without a Burn.st equivalent. */
export const UNCONVERTED_KEYS = [
  "commands", "omnibox", "chrome_url_overrides", "devtools_page", "side_panel", "sidebar_action", "theme",
  "oauth2", "chrome_settings_overrides", "protocol_handlers",
];

/** Keys the converter understands and maps into `burnst-manifest.json`. */
const KNOWN_KEYS = new Set([
  "manifest_version", "name", "short_name", "version", "version_name", "description", "author",
  "homepage_url", "icons", "default_locale", "permissions", "optional_permissions", "host_permissions",
  "optional_host_permissions", "background", "action", "browser_action", "page_action", "options_ui",
  "options_page", "content_scripts", "web_accessible_resources", "declarative_net_request",
  "content_security_policy", "incognito", "minimum_chrome_version", "browser_specific_settings",
  "applications", "update_url", "key", "externally_connectable", "sandbox", "storage", "user_scripts",
]);

export interface ExtensionReport {
  source: "Chrome" | "Firefox";
  manifestVersion: number | string;
  name: string;
  version: string;
  full: string[];
  partial: string[];
  unsupported: string[];
  hostPermissions: string[];
  unconvertedKeys: string[];
  droppedKeys: string[];
  warnings: string[];
  completeness: number;
  fullySupported: boolean;
}

function classify(permission: string): "full" | "partial" | "unsupported" {
  const base = permission.split(".")[0];
  if (UNSUPPORTED_PERMISSIONS.has(permission) || UNSUPPORTED_PERMISSIONS.has(base)) return "unsupported";
  if (permission.startsWith("system.") || permission.startsWith("enterprise.") || permission.startsWith("chromeos")) {
    return "unsupported";
  }
  if (FULL_PERMISSIONS.has(permission)) return "full";
  if (PARTIAL_PERMISSIONS.has(permission)) return "partial";
  return "unsupported";
}

export function analyzeManifest(text: string): { report?: ExtensionReport; error?: string } {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return { error: "JSON invalide : vérifiez les virgules et les guillemets." };
  }
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
    return { error: "Le manifeste doit être un objet JSON." };
  }
  const m = parsed as Record<string, unknown>;
  if (typeof m.name !== "string" || !m.name.trim()) {
    return { error: "Champ « name » manquant." };
  }
  if (m.manifest_version !== 2 && m.manifest_version !== 3) {
    return { error: "« manifest_version » doit valoir 2 ou 3." };
  }

  const isFirefox = Boolean(m.browser_specific_settings || m.browser_action || m.sidebar_action);
  const permissions = Array.isArray(m.permissions) ? m.permissions.filter((p): p is string => typeof p === "string") : [];
  const hosts = Array.isArray(m.host_permissions)
    ? m.host_permissions.filter((p): p is string => typeof p === "string")
    : [];

  const full: string[] = [];
  const partial: string[] = [];
  const unsupported: string[] = [];
  for (const p of permissions) {
    const cls = classify(p);
    if (cls === "full") full.push(p);
    else if (cls === "partial") partial.push(p);
    else unsupported.push(p);
  }

  const unconvertedKeys: string[] = [];
  const droppedKeys: string[] = [];
  for (const key of Object.keys(m)) {
    if (UNCONVERTED_KEYS.includes(key)) unconvertedKeys.push(key);
    else if (!KNOWN_KEYS.has(key)) droppedKeys.push(key);
  }

  const warnings: string[] = [];
  if (droppedKeys.length > 0) warnings.push(`Clés inconnues ignorées : ${droppedKeys.join(", ")}`);
  if (typeof m.background === "object" && m.background !== null) {
    const bg = m.background as Record<string, unknown>;
    if (bg.service_worker) warnings.push("Service worker décrit mais non exécuté par le runtime Burn.st.");
    if (bg.scripts) warnings.push("Scripts d'arrière-plan décrits mais non exécutés par le runtime Burn.st.");
  }
  if (permissions.includes("webRequestBlocking")) {
    warnings.push("webRequestBlocking n'a pas d'équivalent : utiliser declarativeNetRequest.");
  }

  const total = full.length + partial.length + unsupported.length;
  const completeness = total === 0 ? 1 : (full.length + partial.length * 0.5) / total;
  const fullySupported = partial.length === 0 && unsupported.length === 0 && unconvertedKeys.length === 0 && droppedKeys.length === 0;

  return {
    report: {
      source: isFirefox ? "Firefox" : "Chrome",
      manifestVersion: m.manifest_version,
      name: m.name,
      version: typeof m.version === "string" ? m.version : "—",
      full,
      partial,
      unsupported,
      hostPermissions: hosts,
      unconvertedKeys,
      droppedKeys,
      warnings,
      completeness,
      fullySupported,
    },
  };
}
