export type PanelId =
  | "shield"
  | "security"
  | "vault"
  | "tor"
  | "bookmarks"
  | "appearance"
  | "extensions"
  | "settings";

export type ThemeId = "midnight" | "amoled" | "paper" | "nord" | "moss";

export type SearchEngineId = "duckduckgo" | "brave" | "startpage" | "google" | "bing";

export type Density = "confortable" | "compact";

export interface Tab {
  id: string;
  url: string;
  /** Set when the user explicitly bypassed a phishing warning. */
  riskAccepted?: boolean;
  history: string[];
  historyIndex: number;
}

export interface Bookmark {
  id: string;
  title: string;
  url: string;
  folder: string;
  pinned: boolean;
  addedAt: number;
}

export interface ShieldToggles {
  enabled: boolean;
  network: boolean;
  cosmetic: boolean;
  stripTrackingParams: boolean;
  lists: Record<string, boolean>;
}

export interface SecurityToggles {
  phishing: boolean;
  phishingAction: "warn" | "block";
  downloads: boolean;
  quarantine: boolean;
  defenderBridge: boolean;
  /** Demo-only: warn when a simulated page requests a password over HTTP. */
  warnOnInsecureForms: boolean;
}

export interface TorSettings {
  host: string;
  socksPort: number;
  controlPort: number;
  launchDaemon: boolean;
}

export interface Settings {
  theme: ThemeId;
  accent: string;
  radius: number;
  density: Density;
  searchEngine: SearchEngineId;
  homepage: string;
  shield: ShieldToggles;
  security: SecurityToggles;
  tor: TorSettings;
  doNotTrack: boolean;
  blockThirdPartyCookies: boolean;
}

export interface PersistedState {
  tabs: Tab[];
  activeTabId: string;
  settings: Settings;
  bookmarks: Bookmark[];
  folders: string[];
  note: string;
}

export type RiskLevel = "safe" | "suspicious" | "dangerous";

export interface Finding {
  code: string;
  message: string;
  weight: number;
}

export interface PhishReport {
  url: string;
  host: string;
  domain: string;
  score: number;
  level: RiskLevel;
  reasons: Finding[];
}

export interface PendingNavigation {
  url: string;
  report: PhishReport;
}

export interface Toast {
  id: string;
  message: string;
  tone: "info" | "success" | "danger";
}

export type TorStatus = "stopped" | "connecting" | "connected";
