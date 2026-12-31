import type { Bookmark, PanelId, SearchEngineId, Settings, Tab, ThemeId } from "./types";

export const APP_VERSION = "0.1.0";

export interface ThemeDef {
  id: ThemeId;
  label: string;
  hint: string;
  dark: boolean;
  vars: Record<string, string>;
}

/**
 * Five built-in themes, mirrored from `crates/burnst-core/src/theme.rs`.
 * "Minuit" is the historical name of the default graphite & ember palette.
 */
export const THEMES: ThemeDef[] = [
  {
    id: "midnight",
    label: "Minuit",
    hint: "Graphite & braise — thème par défaut",
    dark: true,
    vars: {
      "--bg": "#0d0d0f",
      "--surface": "#151518",
      "--raised": "#1e1e22",
      "--line": "#2b2b31",
      "--ink": "#f2efe9",
      "--muted": "#98948c",
      "--danger": "#ff5c5c",
      "--success": "#57d9a3",
      "--warning": "#f5b44a",
    },
  },
  {
    id: "amoled",
    label: "AMOLED",
    hint: "Noir absolu, contraste maximal",
    dark: true,
    vars: {
      "--bg": "#000000",
      "--surface": "#0b0b0c",
      "--raised": "#171719",
      "--line": "#242427",
      "--ink": "#f5f3ee",
      "--muted": "#8e8b84",
      "--danger": "#ff5c5c",
      "--success": "#57d9a3",
      "--warning": "#f5b44a",
    },
  },
  {
    id: "paper",
    label: "Papier",
    hint: "Papier chaud, encre sombre",
    dark: false,
    vars: {
      "--bg": "#f3efe7",
      "--surface": "#fbf9f4",
      "--raised": "#ece6da",
      "--line": "#dcd4c6",
      "--ink": "#1d1b17",
      "--muted": "#6f685d",
      "--danger": "#c0392b",
      "--success": "#1f7a4d",
      "--warning": "#a15c00",
    },
  },
  {
    id: "nord",
    label: "Nord",
    hint: "Bleu-gris polaire, accent givré",
    dark: true,
    vars: {
      "--bg": "#242933",
      "--surface": "#2e3440",
      "--raised": "#3a4250",
      "--line": "#434c5e",
      "--ink": "#eceff4",
      "--muted": "#a4b0c4",
      "--danger": "#bf616a",
      "--success": "#a3be8c",
      "--warning": "#ebcb8b",
    },
  },
  {
    id: "moss",
    label: "Mousse",
    hint: "Forêt sombre, accent lime",
    dark: true,
    vars: {
      "--bg": "#0c1210",
      "--surface": "#131b18",
      "--raised": "#1d2824",
      "--line": "#293a33",
      "--ink": "#e8f1ec",
      "--muted": "#8fa69a",
      "--danger": "#f87171",
      "--success": "#4ade80",
      "--warning": "#facc15",
    },
  },
];

export const ACCENT_PRESETS: Array<{ hex: string; name: string }> = [
  { hex: "#ff6b35", name: "Braise" },
  { hex: "#f5b44a", name: "Ambre" },
  { hex: "#57d9a3", name: "Menthe" },
  { hex: "#7cc4ff", name: "Givre" },
  { hex: "#c39bff", name: "Lilas" },
  { hex: "#ff7a9c", name: "Corail" },
];

/** Theme-dependent default accent, matching the Rust theme definitions. */
export function defaultAccentFor(theme: ThemeId): string {
  if (theme === "paper") return "#d64b2a";
  if (theme === "nord") return "#88c0d0";
  if (theme === "moss") return "#9ccf4a";
  return "#ff6b35";
}

/** Relative-luminance contrast rule used by `Theme::with_accent`. */
export function accentInk(accent: string): string {
  const hex = accent.replace("#", "");
  if (hex.length !== 6) return "#170b05";
  const r = parseInt(hex.slice(0, 2), 16);
  const g = parseInt(hex.slice(2, 4), 16);
  const b = parseInt(hex.slice(4, 6), 16);
  const luminance = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
  return luminance > 0.35 ? "#170b05" : "#ffffff";
}

export function isValidHex(value: string): boolean {
  return /^#[0-9a-fA-F]{6}$/.test(value);
}

export interface SearchEngineDef {
  id: SearchEngineId;
  label: string;
  bang: string;
  template: (query: string) => string;
}

export const SEARCH_ENGINES: SearchEngineDef[] = [
  {
    id: "duckduckgo",
    label: "DuckDuckGo",
    bang: "ddg",
    template: (q) => `https://duckduckgo.com/?q=${encodeURIComponent(q)}`,
  },
  {
    id: "brave",
    label: "Brave Search",
    bang: "brave",
    template: (q) => `https://search.brave.com/search?q=${encodeURIComponent(q)}`,
  },
  {
    id: "startpage",
    label: "Startpage",
    bang: "sp",
    template: (q) => `https://www.startpage.com/sp/search?query=${encodeURIComponent(q)}`,
  },
  {
    id: "google",
    label: "Google",
    bang: "g",
    template: (q) => `https://www.google.com/search?q=${encodeURIComponent(q)}`,
  },
  {
    id: "bing",
    label: "Bing",
    bang: "b",
    template: (q) => `https://www.bing.com/search?q=${encodeURIComponent(q)}`,
  },
];

export interface PanelDef {
  id: PanelId;
  label: string;
  short: string;
  glyph: string;
}

/**
 * The eight panels in the 4×2 switcher order used by the egui chrome.
 * `glyph` is a two-letter key rendered in the flat tile, matching the house UI.
 */
export const PANELS: PanelDef[] = [
  { id: "shield", label: "Bouclier", short: "Bouclier", glyph: "BC" },
  { id: "security", label: "Sécurité", short: "Sécurité", glyph: "SE" },
  { id: "vault", label: "Coffre", short: "Coffre", glyph: "CF" },
  { id: "tor", label: "Tor", short: "Tor", glyph: "TO" },
  { id: "bookmarks", label: "Favoris", short: "Favoris", glyph: "FA" },
  { id: "appearance", label: "Apparence", short: "Apparence", glyph: "AP" },
  { id: "extensions", label: "Extensions", short: "Extensions", glyph: "EX" },
  { id: "settings", label: "Réglages", short: "Réglages", glyph: "RE" },
];

/** Real engine statistics measured on the bundled lists (31/12/2026). */
export const FILTER_STATS = {
  network: 129_073,
  exceptions: 1_607,
  cosmetic: 28_167,
  unsupported: 682,
  badfilter: 1,
  hosts: 3_572,
};

export interface FilterListDef {
  id: string;
  name: string;
  role: string;
  license: string;
  kind: "abp" | "hosts";
}

export const FILTER_LISTS: FilterListDef[] = [
  {
    id: "easylist",
    name: "EasyList",
    role: "Publicité — règles ABP réseau et cosmétiques",
    license: "CC BY-SA 3.0 / GPLv3",
    kind: "abp",
  },
  {
    id: "easyprivacy",
    name: "EasyPrivacy",
    role: "Traceurs, télémétrie, pixels espions",
    license: "CC BY-SA 3.0 / GPLv3",
    kind: "abp",
  },
  {
    id: "liste_fr",
    name: "Liste FR",
    role: "Publicités et mesure d'audience francophones",
    license: "CC BY-SA 3.0",
    kind: "abp",
  },
  {
    id: "peter-lowe",
    name: "Peter Lowe's hosts",
    role: "Serveurs publicitaires et de suivi (fichier hosts)",
    license: "Voir l'en-tête du fichier",
    kind: "hosts",
  },
];

/** Export Servo issue stats baked into `data/SUMMARY.md`. */
export const ISSUE_STATS = {
  total: 17_300,
  open: 2_924,
  closed: 14_376,
  goodFirstOpen: 5,
  exportedAt: "31/12/2026",
};

export const QUICK_TILES: Array<{ label: string; url: string; hint: string; glyph: string }> = [
  { label: "Servo", url: "https://servo.org/", hint: "servo.org", glyph: "SV" },
  { label: "Burn.st", url: "https://github.com/l1m00ns/burn.st", hint: "github.com", glyph: "BS" },
  { label: "MDN", url: "https://developer.mozilla.org/fr/", hint: "developer.mozilla.org", glyph: "MD" },
  { label: "Rust", url: "https://www.rust-lang.org/fr/", hint: "rust-lang.org", glyph: "RS" },
  { label: "Hacker News", url: "https://news.ycombinator.com/", hint: "news.ycombinator.com", glyph: "HN" },
  { label: "Wikipédia", url: "https://fr.wikipedia.org/", hint: "wikipedia.org", glyph: "WK" },
];

export const DEFAULT_FOLDERS = ["Favoris", "Lecture", "Travail"];

export const DEFAULT_BOOKMARKS: Bookmark[] = [
  {
    id: "bm-servo",
    title: "Servo — moteur web en Rust",
    url: "https://servo.org/",
    folder: "Favoris",
    pinned: true,
    addedAt: 1_767_225_600_000,
  },
  {
    id: "bm-burnst",
    title: "Burn.st sur GitHub",
    url: "https://github.com/l1m00ns/burn.st",
    folder: "Travail",
    pinned: true,
    addedAt: 1_767_225_600_000,
  },
  {
    id: "bm-book",
    title: "Le livre Servo",
    url: "https://book.servo.org/",
    folder: "Lecture",
    pinned: false,
    addedAt: 1_767_225_600_000,
  },
  {
    id: "bm-mdn",
    title: "MDN Web Docs (français)",
    url: "https://developer.mozilla.org/fr/",
    folder: "Favoris",
    pinned: false,
    addedAt: 1_767_225_600_000,
  },
  {
    id: "bm-rust",
    title: "Rust — langage système",
    url: "https://www.rust-lang.org/fr/",
    folder: "Lecture",
    pinned: false,
    addedAt: 1_767_225_600_000,
  },
];

export const NEWTAB_URL = "servo:newtab";

export const DEFAULT_SETTINGS: Settings = {
  theme: "midnight",
  accent: "#ff6b35",
  radius: 10,
  density: "confortable",
  searchEngine: "duckduckgo",
  homepage: NEWTAB_URL,
  shield: {
    enabled: true,
    network: true,
    cosmetic: true,
    stripTrackingParams: true,
    lists: {
      easylist: true,
      easyprivacy: true,
      liste_fr: true,
      "peter-lowe": true,
    },
  },
  security: {
    phishing: true,
    phishingAction: "warn",
    downloads: true,
    quarantine: true,
    defenderBridge: false,
    warnOnInsecureForms: true,
  },
  tor: {
    host: "127.0.0.1",
    socksPort: 9050,
    controlPort: 9051,
    launchDaemon: false,
  },
  doNotTrack: true,
  blockThirdPartyCookies: false,
};

export const DEFAULT_TAB: Tab = {
  id: "tab-initial",
  url: NEWTAB_URL,
  history: [NEWTAB_URL],
  historyIndex: 0,
};
